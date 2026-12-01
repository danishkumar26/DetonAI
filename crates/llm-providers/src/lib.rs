//! LLM provider adapters.

use detonai_llm_core::*;

pub struct OpenAICompatibleProvider {
    config: crate::OpenAICompatibleConfig,
}

pub struct OpenAICompatibleConfig {
    pub invoke_url: String,
    pub model_name: String,
    pub api_key: String,
}

#[async_trait::async_trait]
impl LlmProvider for OpenAICompatibleProvider {
    async fn health_check(&self) -> anyhow::Result<ProviderStatus> {
        Ok(ProviderStatus {
            healthy: false,
            latency_ms: None,
            error: Some("not implemented".into()),
        })
    }
    async fn generate(&self, _request: LlmRequest) -> anyhow::Result<LlmResponse> {
        Err(anyhow::anyhow!("not implemented"))
    }
    async fn stream(&self, _request: LlmRequest) -> anyhow::Result<LlmStream> {
        Err(anyhow::anyhow!("not implemented"))
    }
}
