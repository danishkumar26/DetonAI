//! LLM provider adapters: OpenAI-compatible, Ollama, and vLLM (via OpenAI-compatible).

use async_trait::async_trait;
use detonai_llm_core::*;
use reqwest::Client;
use serde_json::json;
use std::time::Instant;

/// OpenAI-compatible provider adapter. Also serves vLLM and LM Studio since they
/// expose OpenAI-compatible APIs.
pub struct OpenAICompatibleProvider {
    config: ProviderConfig,
    client: Client,
}

impl OpenAICompatibleProvider {
    pub fn new(config: ProviderConfig) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(
                    config.request_timeout_seconds,
                ))
                .build()
                .expect("failed to build HTTP client"),
            config,
        }
    }

    fn chat_completions_url(&self) -> String {
        format!(
            "{}/chat/completions",
            self.config.invoke_url.trim_end_matches('/')
        )
    }

    fn models_url(&self) -> String {
        format!("{}/models", self.config.invoke_url.trim_end_matches('/'))
    }

    /// Mask the API key for logging/display.
    pub fn masked_api_key(&self) -> String {
        match &self.config.api_key {
            Some(key) if !key.is_empty() && key.len() > 4 => {
                let len = key.len();
                format!("****{}", key.get(len - 4..).unwrap_or(""))
            }
            Some(_) => "****".into(),
            _ => "not set".into(),
        }
    }
}

#[async_trait]
impl LlmProvider for OpenAICompatibleProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn capabilities(&self) -> ProviderCapabilities {
        self.config.capabilities.clone()
    }

    async fn health_check(&self) -> anyhow::Result<ProviderStatus> {
        let start = Instant::now();
        let url = self.models_url();
        let mut request = self.client.get(&url);
        if let Some(key) = &self.config.api_key {
            request = request.bearer_auth(key);
        }
        let response = request.send().await?;
        let latency_ms = start.elapsed().as_millis() as u64;
        if response.status().is_success() {
            Ok(ProviderStatus {
                healthy: true,
                latency_ms: Some(latency_ms),
                error: None,
            })
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            Ok(ProviderStatus {
                healthy: false,
                latency_ms: Some(latency_ms),
                error: Some(format!("HTTP {status}: {text}")),
            })
        }
    }

    async fn generate(&self, request: LlmRequest) -> anyhow::Result<LlmResponse> {
        let url = self.chat_completions_url();
        let mut req = self.client.post(&url);
        if let Some(key) = &self.config.api_key {
            req = req.bearer_auth(key);
        }
        let body = json!({
            "model": request.model,
            "messages": request.messages.unwrap_or(json!([{
                "role": "user",
                "content": request.prompt
            }])),
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
            "stream": false
        });
        req = req.json(&body);
        let response = req.send().await?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("OpenAI-compatible error {status}: {text}"));
        }
        let value: serde_json::Value = response.json().await?;
        let text = value
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();
        Ok(LlmResponse {
            text,
            model: request.model,
            usage: value.get("usage").cloned(),
        })
    }

    async fn stream(&self, request: LlmRequest) -> anyhow::Result<LlmStream> {
        let url = self.chat_completions_url();
        let client = self.client.clone();
        let api_key = self.config.api_key.clone();
        let model = request.model.clone();
        let messages = request.messages.unwrap_or(json!([{
            "role": "user",
            "content": request.prompt
        }]));
        let temperature = request.temperature;
        let max_tokens = request.max_tokens;

        let stream = async_stream::stream! {
            let mut req = client.post(&url);
            if let Some(key) = &api_key {
                req = req.bearer_auth(key);
            }
            let body = json!({
                "model": model,
                "messages": messages,
                "temperature": temperature,
                "max_tokens": max_tokens,
                "stream": true
            });
            req = req.json(&body);
            let response = req.send().await;
            let mut response = match response {
                Ok(r) if r.status().is_success() => r,
                Ok(r) => {
                    let status = r.status();
                    let text = r.text().await.unwrap_or_default();
                    yield Err(anyhow::anyhow!("OpenAI-compatible stream error {status}: {text}"));
                    return;
                }
                Err(e) => {
                    yield Err(anyhow::anyhow!("OpenAI-compatible stream request failed: {e}"));
                    return;
                }
            };

            loop {
                let chunk = match response.chunk().await {
                    Ok(Some(c)) => c,
                    Ok(None) => break,
                    Err(e) => {
                        yield Err(anyhow::anyhow!("stream read error: {e}"));
                        break;
                    }
                };

                let text = String::from_utf8_lossy(&chunk);
                for line in text.lines() {
                    let line = line.trim();
                    if let Some(payload) = line.strip_prefix("data: ") {
                        if payload == "[DONE]" {
                            continue;
                        }
                        if let Ok(value) = serde_json::from_str::<serde_json::Value>(payload)
                            && let Some(content) = value
                                .get("choices")
                                .and_then(|c| c.get(0))
                                .and_then(|c| c.get("delta"))
                                .and_then(|d| d.get("content"))
                                .and_then(|c| c.as_str())
                        {
                            yield Ok(content.to_string());
                        }
                    }
                }
            }
        };

        Ok(Box::pin(stream))
    }
}

/// Ollama provider adapter. Ollama uses /api/chat and /api/tags endpoints.
pub struct OllamaProvider {
    config: ProviderConfig,
    client: Client,
}

impl OllamaProvider {
    pub fn new(config: ProviderConfig) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(
                    config.request_timeout_seconds,
                ))
                .build()
                .expect("failed to build HTTP client"),
            config,
        }
    }

    fn chat_url(&self) -> String {
        format!("{}/api/chat", self.config.invoke_url.trim_end_matches('/'))
    }

    fn tags_url(&self) -> String {
        format!("{}/api/tags", self.config.invoke_url.trim_end_matches('/'))
    }

    pub fn masked_api_key(&self) -> String {
        "not required".into()
    }
}

#[async_trait]
impl LlmProvider for OllamaProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn capabilities(&self) -> ProviderCapabilities {
        self.config.capabilities.clone()
    }

    async fn health_check(&self) -> anyhow::Result<ProviderStatus> {
        let start = Instant::now();
        let url = self.tags_url();
        let response = self.client.get(&url).send().await?;
        let latency_ms = start.elapsed().as_millis() as u64;
        if response.status().is_success() {
            Ok(ProviderStatus {
                healthy: true,
                latency_ms: Some(latency_ms),
                error: None,
            })
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            Ok(ProviderStatus {
                healthy: false,
                latency_ms: Some(latency_ms),
                error: Some(format!("HTTP {status}: {text}")),
            })
        }
    }

    async fn generate(&self, request: LlmRequest) -> anyhow::Result<LlmResponse> {
        let url = self.chat_url();
        let mut req = self.client.post(&url);
        let body = json!({
            "model": request.model,
            "messages": request.messages.unwrap_or(json!([{
                "role": "user",
                "content": request.prompt
            }])),
            "stream": false,
            "options": {
                "temperature": request.temperature,
                "num_predict": request.max_tokens
            }
        });
        req = req.json(&body);
        let response = req.send().await?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("Ollama error {status}: {text}"));
        }
        let value: serde_json::Value = response.json().await?;
        let text = value
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();
        Ok(LlmResponse {
            text,
            model: request.model,
            usage: value.get("usage").cloned(),
        })
    }

    async fn stream(&self, request: LlmRequest) -> anyhow::Result<LlmStream> {
        let url = self.chat_url();
        let client = self.client.clone();
        let model = request.model.clone();
        let messages = request.messages.unwrap_or(json!([{
            "role": "user",
            "content": request.prompt
        }]));
        let temperature = request.temperature;
        let max_tokens = request.max_tokens;

        let stream = async_stream::stream! {
            let mut req = client.post(&url);
            let body = json!({
                "model": model,
                "messages": messages,
                "stream": true,
                "options": {
                    "temperature": temperature,
                    "num_predict": max_tokens
                }
            });
            req = req.json(&body);
            let response = req.send().await;
            let mut response = match response {
                Ok(r) if r.status().is_success() => r,
                Ok(r) => {
                    let status = r.status();
                    let text = r.text().await.unwrap_or_default();
                    yield Err(anyhow::anyhow!("Ollama stream error {status}: {text}"));
                    return;
                }
                Err(e) => {
                    yield Err(anyhow::anyhow!("Ollama stream request failed: {e}"));
                    return;
                }
            };

            loop {
                let chunk = match response.chunk().await {
                    Ok(Some(c)) => c,
                    Ok(None) => break,
                    Err(e) => {
                        yield Err(anyhow::anyhow!("stream read error: {e}"));
                        break;
                    }
                };

                let text = String::from_utf8_lossy(&chunk);
                for line in text.lines() {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
                        if let Some(content) = value
                            .get("message")
                            .and_then(|m| m.get("content"))
                            .and_then(|c| c.as_str())
                        {
                            yield Ok(content.to_string());
                        }
                        if value.get("done").and_then(|d| d.as_bool()).unwrap_or(false) {
                            return;
                        }
                    }
                }
            }
        };

        Ok(Box::pin(stream))
    }
}
