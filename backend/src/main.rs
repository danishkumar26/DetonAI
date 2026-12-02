use axum::{
    middleware,
    routing::get,
    Router,
};
use std::sync::Arc;
use std::time::Duration;
use tower_http::{
    cors::{CorsLayer},
    limit::RequestBodyLimitLayer,
    trace::TraceLayer,
    timeout::TimeoutLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod auth;
mod ai;
mod analyses;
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

    // JWT secret from env, with a dev-only fallback that is logged as a warning.
    let jwt_secret = std::env::var("DETONAI_JWT_SECRET").unwrap_or_else(|_| {
        tracing::warn!(
            "DETONAI_JWT_SECRET not set; using insecure development default"
        );
        "dev-secret-change-me".to_string()
    });
    let auth_state = Arc::new(auth::AuthState::new(&jwt_secret));

    // Initialize AI infrastructure
    let router = Arc::new(detonai_ai_orchestrator::ModelRouter::new());
    let manager = Arc::new(detonai_ai_orchestrator::ProviderManager::new());

    // Register default local provider if configured
    if !cfg.llm.providers.is_empty() {
        for (name, pc) in &cfg.llm.providers {
            let provider: Arc<dyn detonai_llm_core::LlmProvider> =
                match pc.provider_type.as_str() {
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
                    "ollama" => {
                        Arc::new(detonai_llm_providers::OllamaProvider::new(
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

    // Public routes (no auth required)
    let public = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/system/health", get(health::health))
        .merge(auth::routes(Arc::clone(&auth_state)))
        .merge(ai::routes(ai::AiState {
            router: Arc::clone(&router),
            manager: Arc::clone(&manager),
        }))
        .merge(analyses::routes())
        .merge(samples::routes())
        .merge(workers::routes());

    // Protected routes (require auth)
    let protected = Router::new()
        // TODO: add protected sample/analysis/worker write routes here as they are implemented
        .route_layer(middleware::from_fn_with_state(
            Arc::clone(&auth_state),
            auth::auth_middleware,
        ));

    // Compose: public routes first, then protected.
    let app = Router::new()
        .merge(public)
        .merge(protected)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive()) // TODO: restrict to allowed origins in production
        .layer(RequestBodyLimitLayer::new(
            (cfg.analysis.max_file_size_mb * 1024 * 1024) as usize,
        ))
        .layer(TimeoutLayer::new(Duration::from_secs(cfg.llm.request_timeout_seconds)))
        .fallback(root_handler);

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    tracing::info!("DetonAI backend listening on {}", cfg.addr());

    axum::serve(listener, app).await?;
    Ok(())
}

async fn root_handler() -> &'static str {
    "DetonAI backend. See /health and /api/v1/system/health"
}
