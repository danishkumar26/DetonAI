use config::{Config, File};
use serde::Deserialize;
use std::path::Path;
use tracing::{info, warn};

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub application: ApplicationConfig,
    pub server: ServerConfig,
    pub llm: LlmConfig,
    pub analysis: AnalysisConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicationConfig {
    pub name: String,
    pub environment: String,
    pub log_level: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmConfig {
    pub default_provider: String,
    pub request_timeout_seconds: u64,
    pub max_retries: u32,
    pub enable_streaming: bool,
    pub providers: std::collections::HashMap<String, LlmProviderConfig>,
    pub routing: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmProviderConfig {
    pub provider_type: String,
    pub invoke_url: String,
    pub model_name: String,
    pub api_key: String,
    pub enabled: bool,
    pub supports_streaming: bool,
    pub supports_tools: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnalysisConfig {
    pub default_network_mode: String,
    pub max_file_size_mb: u64,
    pub default_timeout_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SecurityConfig {
    pub require_tls: bool,
    pub allow_external_ai: bool,
    pub allow_external_intelligence: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("configuration load failed: {0}")]
    Load(String),

    #[error("configuration file not found: {0}")]
    NotFound(String),
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Err(ConfigError::NotFound(path.display().to_string()));
        }

        let mut builder = Config::builder();
        builder = builder.add_source(File::from(path).required(true));

        // Environment variable overrides with DETONAI_ prefix
        builder = builder.add_source(
            config::Environment::with_prefix("DETONAI")
                .separator("__")
                .try_parsing(true),
        );

        let settings = builder
            .build()
            .map_err(|e| ConfigError::Load(e.to_string()))?;
        let cfg: AppConfig = settings
            .try_deserialize()
            .map_err(|e| ConfigError::Load(e.to_string()))?;

        info!(
            "loaded config: environment={} server={}:{} llm_default={}",
            cfg.application.environment, cfg.server.host, cfg.server.port, cfg.llm.default_provider
        );

        if cfg.security.allow_external_ai {
            warn!("external AI calls are enabled — ensure this is intentional");
        }
        if cfg.security.allow_external_intelligence {
            warn!("external threat intelligence lookups are enabled — ensure this is intentional");
        }

        Ok(cfg)
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}
