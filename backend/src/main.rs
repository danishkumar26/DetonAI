use axum::{
    routing::get,
    Router,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod health;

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

    let app = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/system/health", get(health::health))
        .fallback(root_handler);

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    tracing::info!("DetonAI backend listening on {}", cfg.addr());

    axum::serve(listener, app).await?;
    Ok(())
}

async fn root_handler() -> &'static str {
    "DetonAI backend. See /health and /api/v1/system/health"
}
