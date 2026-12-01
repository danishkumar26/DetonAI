//! LLM core abstractions: provider trait, request/response types, routing.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// A request to an LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub model: String,
    pub prompt: Option<String>,
    pub messages: Option<serde_json::Value>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
}

/// A response from an LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmResponse {
    pub text: String,
    pub model: String,
    pub usage: Option<serde_json::Value>,
}

/// A stream of response chunks from an LLM provider.
pub type LlmStream = futures_util::stream::BoxStream<'static, anyhow::Result<String>>;

/// Health status of an LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderStatus {
    pub healthy: bool,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

/// Capabilities declared by a provider. Never assume all providers support everything.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderCapabilities {
    pub supports_streaming: bool,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_structured_json: bool,
}

/// A configured LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub provider_type: String,
    pub invoke_url: String,
    pub model_name: String,
    pub api_key: Option<String>,
    pub enabled: bool,
    pub capabilities: ProviderCapabilities,
    pub request_timeout_seconds: u64,
    pub max_retries: u32,
}

/// The LLM provider trait. Providers must be Send + Sync for use across async tasks.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    /// Returns the provider's name.
    fn name(&self) -> &str;

    /// Returns declared capabilities.
    fn capabilities(&self) -> ProviderCapabilities;

    /// Health check: verify the provider is reachable and responsive.
    async fn health_check(&self) -> anyhow::Result<ProviderStatus>;

    /// Generate a single (non-streaming) response.
    async fn generate(&self, request: LlmRequest) -> anyhow::Result<LlmResponse>;

    /// Stream response chunks.
    async fn stream(&self, request: LlmRequest) -> anyhow::Result<LlmStream>;
}

/// Result of a provider health check, including the provider name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderHealthResult {
    pub name: String,
    pub healthy: bool,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}
