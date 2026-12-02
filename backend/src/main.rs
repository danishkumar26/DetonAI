use axum::{Router, middleware, routing::get};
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

    let ai_routes = ai::routes(ai::AiState {
        router: Arc::clone(&router),
        manager: Arc::clone(&_manager),
    });

    let allowed_origins: Vec<axum::http::HeaderValue> = std::env::var("DETONAI_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    // Compose: public routes first, then protected.
    let app = app_routes(Arc::clone(&auth_state), ai_routes)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(allowed_origins)
                .allow_methods([
                    axum::http::Method::GET,
                    axum::http::Method::POST,
                    axum::http::Method::DELETE,
                ])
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
        )));

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    tracing::info!("DetonAI backend listening on {}", cfg.addr());

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}

fn app_routes(auth_state: Arc<auth::AuthState>, ai_routes: Router) -> Router {
    // Only health and login are public.
    let public = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/system/health", get(health::health))
        .merge(auth::public_routes().with_state(Arc::clone(&auth_state)));
    // Every authenticated endpoint is composed before auth middleware is applied.
    let protected = Router::new()
        .merge(auth::authenticated_routes().with_state(Arc::clone(&auth_state)))
        .merge(analyses::routes())
        .merge(samples::routes())
        .merge(workers::routes())
        .merge(ai_routes)
        .route_layer(middleware::from_fn_with_state(
            auth_state,
            auth::auth_middleware,
        ));
    Router::new()
        .merge(public)
        .merge(protected)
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
        http::{Request, StatusCode, header},
    };
    use tower::ServiceExt;

    fn test_auth() -> (Arc<auth::AuthState>, String, String) {
        let mut state = auth::AuthState::new("integration-test-secret-0123456789").unwrap();
        state.set_test_revocation_path(
            std::env::temp_dir().join(format!("detonai-api-revoked-{}.json", uuid::Uuid::new_v4())),
        );
        let hash = bcrypt::hash("correct horse battery", 4).unwrap();
        for (name, role) in [
            ("viewer", auth::Role::Viewer),
            ("analyst", auth::Role::Analyst),
        ] {
            state.add_test_user(auth::UserRecord {
                id: name.into(),
                username: name.into(),
                password_hash: hash.clone(),
                role,
                tenant_id: "tenant-a".into(),
            });
        }
        let viewer = state
            .create_token(state.test_user("viewer").unwrap())
            .unwrap();
        let analyst = state
            .create_token(state.test_user("analyst").unwrap())
            .unwrap();
        (Arc::new(state), viewer, analyst)
    }

    async fn send(
        app: Router,
        method: &str,
        uri: &str,
        token: Option<&str>,
    ) -> axum::response::Response {
        let mut req = Request::builder().method(method).uri(uri);
        req = req.header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        app.oneshot(req.body(Body::from("{}")).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn public_auth_routes_and_role_boundaries_are_enforced() {
        let (state, viewer, analyst) = test_auth();
        let ai_routes = ai::routes(ai::AiState {
            router: Arc::new(detonai_ai_orchestrator::ModelRouter::new()),
            manager: Arc::new(detonai_ai_orchestrator::ProviderManager::new()),
        });
        let app = app_routes(Arc::clone(&state), ai_routes).layer(
            CorsLayer::new()
                .allow_origin(tower_http::cors::AllowOrigin::list([
                    axum::http::HeaderValue::from_static("http://localhost:5173"),
                ]))
                .allow_methods([axum::http::Method::GET, axum::http::Method::POST])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]),
        );
        assert_eq!(
            send(app.clone(), "GET", "/health", None).await.status(),
            StatusCode::OK
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/system/health", None)
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/analyses", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/samples", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/workers", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/ai/agents", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/auth/me", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/auth/me", Some("invalid"))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/auth/logout", None)
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/auth/me", Some(&viewer))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/analyses", Some(&viewer))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/samples", Some(&viewer))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/workers", Some(&viewer))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/ai/providers", Some(&viewer))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/analyses", Some(&analyst))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            send(app.clone(), "POST", "/api/v1/auth/logout", Some(&analyst))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            send(app.clone(), "GET", "/api/v1/auth/me", Some(&analyst))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );

        let login_req = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/login")
            .extension(axum::extract::ConnectInfo(
                "127.0.0.1:3000".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"username":"analyst","password":"correct horse battery"}"#,
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(login_req).await.unwrap().status(),
            StatusCode::OK
        );
        let invalid_req = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/login")
            .extension(axum::extract::ConnectInfo(
                "127.0.0.1:3001".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"username":"analyst","password":"wrong"}"#))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(invalid_req).await.unwrap().status(),
            StatusCode::UNAUTHORIZED
        );

        let cors_req = Request::builder()
            .method("OPTIONS")
            .uri("/health")
            .header(header::ORIGIN, "https://unapproved.example")
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
            .body(Body::empty())
            .unwrap();
        let cors_response = app.oneshot(cors_req).await.unwrap();
        assert!(
            !cors_response
                .headers()
                .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
        );
    }
}
