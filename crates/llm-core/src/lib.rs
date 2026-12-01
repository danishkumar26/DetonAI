//! LLM core abstractions: provider trait, request/response types.

use async_trait::async_trait;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LlmRequest {
    pub model: String,
    pub prompt: Option<String>,
    pub messages: Option<serde_json::Value>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LlmResponse {
    pub text: String,
    pub model: String,
    pub usage: Option<serde_json::Value>,
}

pub type LlmStream = futures_util::stream::BoxStream<'static, anyhow::Result<String>>;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProviderStatus {
    pub healthy: bool,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn health_check(&self) -> anyhow::Result<ProviderStatus>;
    async fn generate(&self, request: LlmRequest) -> anyhow::Result<LlmResponse>;
    async fn stream(&self, request: LlmRequest) -> anyhow::Result<LlmStream>;
}
