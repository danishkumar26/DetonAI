//! Shared types for all AI agents.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Common input for any AI agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInput {
    pub analysis_id: Uuid,
    pub evidence_ids: Vec<Uuid>,
    pub context: serde_json::Value,
    pub model: String,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

/// Common output from any AI agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentOutput {
    pub agent_name: String,
    pub model_used: String,
    pub findings: Vec<Finding>,
    pub confidence: f32,
    pub token_usage: Option<serde_json::Value>,
    pub processing_time_ms: u64,
}

/// An AI finding backed by evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub finding_id: Uuid,
    pub title: String,
    pub category: String,
    pub confidence: f32,
    pub evidence_ids: Vec<Uuid>,
    pub status: FindingStatus,
    pub description: String,
}

/// Finding status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FindingStatus {
    Observed,
    Hypothesis,
    Rejected,
}

/// Agent configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentConfig {
    pub name: String,
    pub model: String,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub timeout_seconds: u32,
    pub max_retries: u32,
}

/// Agent trait that all analysis agents implement.
#[async_trait::async_trait]
pub trait AiAgent: Send + Sync {
    fn name(&self) -> &str;
    fn config(&self) -> &AgentConfig;
    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput>;
    fn health_check(&self) -> bool;
}
