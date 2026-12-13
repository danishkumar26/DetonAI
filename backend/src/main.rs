use axum::{Router, middleware, routing::get};
use auth::AuthState;
use std::sync::Arc;
use std::time::Duration;
use tower_http::{
    cors::CorsLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer, trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod ai;
mod analyses;
mod auth;
mod health;
mod samples;
mod workers;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("DETONAI_LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config_path = std::path::Path::new("config/config.toml");
    let cfg = if config_path.exists() {
        detonai_config::AppConfig::load(config_path)?
    } else {
        tracing::warn!("config/config.toml not found; using defaults");
        detonai_config::AppConfig {
            application: detonai_config::ApplicationConfig {
                name: "DetonAI".into(),
                environment: "development".into(),
                log_level: "info".into(),
            },
            server: detonai_config::ServerConfig {
                host: "127.0.0.1".into(),
                port: 8080,
            },
            llm: detonai_config::LlmConfig {
                default_provider: "local".into(),
                request_timeout_seconds: 120,
                max_retries: 3,
                enable_streaming: true,
                providers: Default::default(),
                routing: Default::default(),
            },
            analysis: detonai_config::AnalysisConfig {
                default_network_mode: "offline".into(),
                max_file_size_mb: 100,
                default_timeout_seconds: 600,
            },
            security: detonai_config::SecurityConfig {
                require_tls: false,
                allow_external_ai: false,
                allow_external_intelligence: false,
            },
        }
    };

    // JWT secret from env — required, must be at least 32 characters.
    let jwt_secret = std::env::var("DETONAI_JWT_SECRET")
        .map_err(|_| anyhow::anyhow!("DETONAI_JWT_SECRET must be set"))
        .and_then(|s| {
            if s.len() < 32 {
                Err(anyhow::anyhow!(
                    "DETONAI_JWT_SECRET must be at least 32 characters"
                ))
            } else {
                Ok(s)
            }
        })?;
    let auth_state = Arc::new(auth::AuthState::new(&jwt_secret)?);

    // Initialize AI infrastructure
    let router = Arc::new(detonai_ai_orchestrator::ModelRouter::new());
    let _manager = Arc::new(detonai_ai_orchestrator::ProviderManager::new());

    // Register default local provider if configured
    if !cfg.llm.providers.is_empty() {
        for (name, pc) in &cfg.llm.providers {
            let provider: Arc<dyn detonai_llm_core::LlmProvider> = match pc.provider_type.as_str() {
                "openai_compatible" | "vllm" => {
                    Arc::new(detonai_llm_providers::OpenAICompatibleProvider::new(
                        detonai_llm_core::ProviderConfig {
                            name: name.clone(),
                            provider_type: pc.provider_type.clone(),
                            invoke_url: pc.invoke_url.clone(),
                            model_name: pc.model_name.clone(),
                            api_key: if pc.api_key.is_empty() {
                                None
                            } else {
                                Some(pc.api_key.clone())
                            },
                            enabled: pc.enabled,
                            capabilities: Default::default(),
                            request_timeout_seconds: cfg.llm.request_timeout_seconds,
                            max_retries: cfg.llm.max_retries,
                        },
                    ))
                }
                "ollama" => Arc::new(detonai_llm_providers::OllamaProvider::new(
                    detonai_llm_core::ProviderConfig {
                        name: name.clone(),
                        provider_type: pc.provider_type.clone(),
                        invoke_url: pc.invoke_url.clone(),
                        model_name: pc.model_name.clone(),
                        api_key: if pc.api_key.is_empty() {
                            None
                        } else {
                            Some(pc.api_key.clone())
                        },
                        enabled: pc.enabled,
                        capabilities: Default::default(),
                        request_timeout_seconds: cfg.llm.request_timeout_seconds,
                        max_retries: cfg.llm.max_retries,
                    },
                )),
                _ => continue,
            };
            router.register_provider(name.clone(), provider).await;
        }
    }

    // Set up routing from config
    for (task, provider) in &cfg.llm.routing {
        router.set_route(task.clone(), provider.clone()).await;
    }
    router
        .set_default(Some(cfg.llm.default_provider.clone()))
        .await;

    // Public routes (no auth required). login is public: it's how you obtain a token.
    // Protected routes (require a valid JWT): logout, /me, samples, workers, analyses.
    let app = build_app(auth_state, &cfg);

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    tracing::info!("DetonAI backend listening on {}", cfg.addr());

    axum::serve(listener, app).await?;
    Ok(())
}

/// Build the axum router: public routes (health, login) plus protected routes
/// (logout, /me, samples, workers, analyses) guarded by `auth_middleware`.
fn build_app(auth_state: Arc<AuthState>, cfg: &detonai_config::AppConfig) -> Router<()> {
    // Public routes (no auth required). login is public: it's how you obtain a token.
    let public = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/system/health", get(health::health))
        .merge(auth::routes(Arc::clone(&auth_state)));

    // Protected routes (require a valid JWT).
    let protected = Router::new()
        .merge(auth::protected_routes(Arc::clone(&auth_state)))
        .merge(samples::routes())
        .merge(workers::routes())
        .merge(analyses::routes())
        .route_layer(middleware::from_fn_with_state(
            Arc::clone(&auth_state),
            auth::auth_middleware,
        ));

    Router::new()
        .merge(public)
        .merge(protected)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(tower_http::cors::AllowOrigin::any())
                .allow_methods([axum::http::Method::GET, axum::http::Method::POST])
                .allow_headers([
                    axum::http::header::CONTENT_TYPE,
                    axum::http::header::AUTHORIZATION,
                ]),
        )
        .layer(RequestBodyLimitLayer::new(
            (cfg.analysis.max_file_size_mb * 1024 * 1024) as usize,
        ))
        .layer(TimeoutLayer::new(Duration::from_secs(
            cfg.llm.request_timeout_seconds,
        )))
        .fallback(root_handler)
}

async fn root_handler() -> &'static str {
    "DetonAI backend. See /health and /api/v1/system/health"
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Method, Request, StatusCode, header},
    };
    use tower::ServiceExt;

    fn test_config() -> detonai_config::AppConfig {
        detonai_config::AppConfig {
            application: detonai_config::ApplicationConfig {
                name: "test".into(),
                environment: "test".into(),
                log_level: "info".into(),
            },
            server: detonai_config::ServerConfig {
                host: "127.0.0.1".into(),
                port: 8080,
            },
            llm: detonai_config::LlmConfig {
                default_provider: "local".into(),
                request_timeout_seconds: 30,
                max_retries: 3,
                enable_streaming: true,
                providers: Default::default(),
                routing: Default::default(),
            },
            analysis: detonai_config::AnalysisConfig {
                default_network_mode: "offline".into(),
                max_file_size_mb: 100,
                default_timeout_seconds: 600,
            },
            security: detonai_config::SecurityConfig {
                require_tls: false,
                allow_external_ai: false,
                allow_external_intelligence: false,
            },
        }
    }

    fn post_json(path: &str) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn protected_routes_require_authentication() {
        // Tests set process-wide env vars; safe here because this is a single-threaded test binary.
        let hash = bcrypt::hash("password", bcrypt::DEFAULT_COST).unwrap();
        unsafe {
            std::env::set_var("DETONAI_JWT_SECRET", "01234567890123456789012345678901");
            std::env::set_var("DETONAI_ADMIN_USER", "admin");
            std::env::set_var("DETONAI_ADMIN_PASSWORD_HASH", &hash);
        }

        let secret = std::env::var("DETONAI_JWT_SECRET").unwrap();
        let auth_state = Arc::new(AuthState::new(&secret).unwrap());
        let app = build_app(auth_state.clone(), &test_config());

        // State-changing endpoints reject unauthenticated requests.
        assert_eq!(
            app.clone()
                .oneshot(post_json("/api/v1/samples"))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.clone()
                .oneshot(post_json("/api/v1/workers"))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let delete_worker = Request::builder()
            .method(Method::DELETE)
            .uri("/api/v1/workers/1")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone()
                .oneshot(delete_worker)
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );

        // login is public and issues a token for valid credentials.
        let login = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"username":"admin","password":"password"}"#))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(login).await.unwrap().status(),
            StatusCode::OK
        );

        // /me is protected: 401 without a token, 200 with a valid JWT.
        let me_no_auth = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/auth/me")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone()
                .oneshot(me_no_auth)
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );

        let token = auth_state
            .create_token("user-1", "admin", "admin", "tenant-1")
            .unwrap();
        let mut me_auth = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/auth/me")
            .body(Body::empty())
            .unwrap();
        me_auth
            .headers_mut()
            .insert(header::AUTHORIZATION, format!("Bearer {token}").parse().unwrap());
        assert_eq!(
            app.clone()
                .oneshot(me_auth)
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );

        // health stays public.
        let health = Request::builder()
            .method(Method::GET)
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone()
                .oneshot(health)
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
    }
}
