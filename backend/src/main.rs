use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod health;
mod ai;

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

    // Initialize AI infrastructure
    let router = Arc::new(detonai_ai_orchestrator::ModelRouter::new());
    let manager = Arc::new(detonai_ai_orchestrator::ProviderManager::new(Arc::clone(&router)));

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
    router.set_default(Some(cfg.llm.default_provider.clone())).await;

    let app = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/system/health", get(health::health))
        .merge(ai::routes(ai::AiState { router, manager }))
        .fallback(root_handler);

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    tracing::info!("DetonAI backend listening on {}", cfg.addr());

    axum::serve(listener, app).await?;
    Ok(())
}

async fn root_handler() -> &'static str {
    "DetonAI backend. See /health and /api/v1/system/health"
}
