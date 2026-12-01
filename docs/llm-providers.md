# LLM Providers

## Model-agnostic design

DetonAI does not hardcode a model vendor. Users configure invoke URL, model name, and API key per provider through configuration files, without changing source code.

## Supported providers

- OpenAI
- OpenAI-compatible APIs
- Anthropic
- Ollama
- vLLM
- LM Studio
- Self-hosted inference servers
- Other OpenAI-compatible providers

## Provider abstraction

```rust
#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    async fn health_check(&self) -> anyhow::Result<ProviderStatus>;
    async fn generate(&self, request: LlmRequest) -> anyhow::Result<LlmResponse>;
    async fn stream(&self, request: LlmRequest) -> anyhow::Result<LlmStream>;
}
```

Provider-specific functionality is represented through explicit capability metadata (`supports_streaming`, `supports_tools`). Never assume all providers support function calling, vision, structured JSON, or streaming.

## Routing

Each task can use a different configured model:

- Static analysis → fast local model
- Behavioral analysis → strong reasoning model
- Network analysis → efficient model
- Reverse engineering → code-specialized model
- Final reporting → strong reasoning model
- Reviewer → independent configured model

Features: agent-specific assignment, task-specific routing, fallback providers, health-aware routing, timeout-aware fallback, local-only routing, cloud-only routing, cost/token tracking, usage limits, capability validation.

## Offline mode

When `allow_external_ai = false`, no external AI calls are made. Local-only routing is enforced.

## Secrets

API keys are never exposed to the frontend, never logged, and never committed.
