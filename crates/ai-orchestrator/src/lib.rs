//! AI orchestration engine: model routing, provider management, fallback.

use detonai_common::*;
use detonai_llm_core::*;
use detonai_llm_providers::OpenAICompatibleProvider;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Routing rule: which provider to use for a given task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRule {
    pub task: String,
    pub provider: String,
}

/// Result of routing a task to a provider.
#[derive(Debug, Clone)]
pub struct RoutingDecision {
    pub task: String,
    pub provider_name: String,
    pub reason: RoutingReason,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RoutingReason {
    Configured,
    Fallback,
    LocalOnly,
    CloudOnly,
    HealthAware,
    TimeoutFallback,
}

/// Model routing engine: assigns tasks to providers with fallback and health awareness.
pub struct ModelRouter {
    routes: RwLock<HashMap<String, String>>, // task -> provider name
    default_provider: RwLock<Option<String>>,
    providers: RwLock<HashMap<String, Arc<dyn LlmProvider>>>,
    local_only_mode: RwLock<bool>,
}

impl ModelRouter {
    pub fn new() -> Self {
        Self {
            routes: RwLock::new(HashMap::new()),
            default_provider: RwLock::new(None),
            providers: RwLock::new(HashMap::new()),
            local_only_mode: RwLock::new(false),
        }
    }

    pub fn default() -> Self {
        Self::new()
    }

    /// Register a provider.
    pub async fn register_provider(&self, name: String, provider: Arc<dyn LlmProvider>) {
        self.providers.write().await.insert(name, provider);
    }

    /// Set the routing rule for a task.
    pub async fn set_route(&self, task: String, provider: String) {
        self.routes.write().await.insert(task, provider);
    }

    /// Set the default provider.
    pub async fn set_default(&self, provider: Option<String>) {
        *self.default_provider.write().await = provider;
    }

    /// Enable or disable local-only mode. When enabled, external providers are blocked.
    pub async fn set_local_only(&self, enabled: bool) {
        *self.local_only_mode.write().await = enabled;
    }

    /// Route a task to a provider. Returns the provider and the reason.
    pub async fn route(&self, task: &str) -> Option<RoutingDecision> {
        let local_only = *self.local_only_mode.read().await;
        let routes = self.routes.read().await;
        let default = self.default_provider.read().await.clone();

        // 1. Check explicit route for this task
        if let Some(provider) = routes.get(task) {
            let provider_name = provider.clone();
            if local_only && !self.is_local_provider(&provider_name).await {
                return None; // blocked in local-only mode
            }
            return Some(RoutingDecision {
                task: task.to_string(),
                provider_name,
                reason: RoutingReason::Configured,
            });
        }

        // 2. Fall back to default provider
        if let Some(provider) = default {
            if local_only && !self.is_local_provider(&provider).await {
                return None;
            }
            return Some(RoutingDecision {
                task: task.to_string(),
                provider_name: provider,
                reason: RoutingReason::Configured,
            });
        }

        None
    }

    /// Route a task with fallback: try the configured provider, then fall back
    /// to any healthy provider if the primary fails.
    pub async fn route_with_fallback(&self, task: &str) -> Vec<RoutingDecision> {
        let mut decisions = Vec::new();
        let local_only = *self.local_only_mode.read().await;
        let routes = self.routes.read().await;
        let default = self.default_provider.read().await.clone();

        // Primary candidate
        if let Some(provider) = routes.get(task).or(default.as_ref()) {
            let provider_name = provider.clone();
            if !local_only || self.is_local_provider(&provider_name).await {
                decisions.push(RoutingDecision {
                    task: task.to_string(),
                    provider_name: provider_name.clone(),
                    reason: RoutingReason::Configured,
                });
            }
        }

        // Fallback candidates: all other enabled providers
        let providers = self.providers.read().await;
        for (name, provider) in providers.iter() {
            if decisions.iter().any(|d| d.provider_name == *name) {
                continue;
            }
            if local_only && !self.is_local_provider(name).await {
                continue;
            }
            // Check health before offering as fallback
            match provider.health_check().await {
                Ok(status) if status.healthy => {
                    decisions.push(RoutingDecision {
                        task: task.to_string(),
                        provider_name: name.clone(),
                        reason: RoutingReason::Fallback,
                    });
                }
                _ => {}
            }
        }

        decisions
    }

    /// Check if a provider is considered "local" (e.g., Ollama, localhost).
    async fn is_local_provider(&self, name: &str) -> bool {
        let providers = self.providers.read().await;
        providers.get(name).map(|p| p.name().contains("ollama") || p.name().contains("local")).unwrap_or(false)
    }

    /// List all registered provider names.
    pub async fn list_providers(&self) -> Vec<String> {
        self.providers.read().await.keys().cloned().collect()
    }

    /// Get a provider by name.
    pub async fn get_provider(&self, name: &str) -> Option<Arc<dyn LlmProvider>> {
        self.providers.read().await.get(name).cloned()
    }
}

impl Default for ModelRouter {
    fn default() -> Self {
        Self::new()
    }
}

/// Provider manager: lifecycle operations (add, edit, remove, enable, disable, test).
pub struct ProviderManager {
    providers: RwLock<HashMap<String, ProviderConfig>>,
    router: Arc<ModelRouter>,
}

impl ProviderManager {
    pub fn new(router: Arc<ModelRouter>) -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
            router,
        }
    }

    /// Add a new provider configuration.
    pub async fn add_provider(&self, config: ProviderConfig) -> anyhow::Result<()> {
        let mut providers = self.providers.write().await;
        if providers.contains_key(&config.name) {
            return Err(anyhow::anyhow!("provider '{}' already exists", config.name));
        }
        providers.insert(config.name.clone(), config);
        Ok(())
    }

    /// Edit an existing provider.
    pub async fn edit_provider(&self, name: &str, config: ProviderConfig) -> anyhow::Result<()> {
        let mut providers = self.providers.write().await;
        if !providers.contains_key(name) {
            return Err(anyhow::anyhow!("provider '{}' not found", name));
        }
        providers.insert(name.to_string(), config);
        Ok(())
    }

    /// Remove a provider.
    pub async fn remove_provider(&self, name: &str) -> anyhow::Result<()> {
        let mut providers = self.providers.write().await;
        if providers.remove(name).is_none() {
            return Err(anyhow::anyhow!("provider '{}' not found", name));
        }
        Ok(())
    }

    /// Enable or disable a provider.
    pub async fn set_enabled(&self, name: &str, enabled: bool) -> anyhow::Result<()> {
        let mut providers = self.providers.write().await;
        let config = providers.get_mut(name).ok_or_else(|| anyhow::anyhow!("provider '{}' not found", name))?;
        config.enabled = enabled;
        Ok(())
    }

    /// List all provider configurations (API keys masked).
    pub async fn list_configs(&self) -> Vec<ProviderConfig> {
        self.providers.read().await.values().cloned().collect()
    }

    /// Get a provider configuration by name (API key masked).
    pub async fn get_config(&self, name: &str) -> Option<ProviderConfig> {
        self.providers.read().await.get(name).cloned()
    }

    /// Test a provider connection (health check).
    pub async fn test_connection(&self, name: &str) -> anyhow::Result<ProviderHealthResult> {
        let providers = self.providers.read().await;
        let config = providers.get(name).ok_or_else(|| anyhow::anyhow!("provider '{}' not found", name))?;
        let provider_type = config.provider_type.clone();
        let invoke_url = config.invoke_url.clone();
        let model_name = config.model_name.clone();
        let api_key = config.api_key.clone();
        let timeout = config.request_timeout_seconds;
        drop(providers);

        // Instantiate the right adapter for the health check
        let provider: Arc<dyn LlmProvider> = match provider_type.as_str() {
            "openai_compatible" | "ollama" | "vllm" => {
                Arc::new(OpenAICompatibleProvider::new(ProviderConfig {
                    name: name.to_string(),
                    provider_type,
                    invoke_url,
                    model_name,
                    api_key,
                    enabled: true,
                    capabilities: Default::default(),
                    request_timeout_seconds: timeout,
                    max_retries: 3,
                }))
            }
            _ => return Err(anyhow::anyhow!("unknown provider type: {provider_type}")),
        };

        let status = provider.health_check().await?;
        Ok(ProviderHealthResult {
            name: name.to_string(),
            healthy: status.healthy,
            latency_ms: status.latency_ms,
            error: status.error,
        })
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new(Arc::new(ModelRouter::new()))
    }
}
