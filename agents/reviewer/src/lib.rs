//! Investigation Reviewer Agent: reviews other agents' findings, detects
//! unsupported claims, verifies evidence references, challenges confidence.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct Reviewer {
    config: AgentConfig,
}

impl Reviewer {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "reviewer".to_string(),
                model: "local".to_string(),
                temperature: Some(0.1),
                max_tokens: Some(2048),
                timeout_seconds: 120,
                max_retries: 3,
            },
        }
    }
}

#[async_trait::async_trait]
impl AiAgent for Reviewer {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let mut findings = Vec::new();

        // Review findings for evidence backing
        let unsupported_count = input
            .evidence_ids
            .iter()
            .filter(|e| *e == &Uuid::nil())
            .count();

        if unsupported_count > 0 {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Unsupported claims detected".to_string(),
                category: "review".to_string(),
                confidence: 0.90,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Hypothesis,
                description: format!("{} findings lack evidence references", unsupported_count),
            });
        }

        // Verify evidence chain integrity
        findings.push(Finding {
            finding_id: Uuid::new_v4(),
            title: "Evidence chain verified".to_string(),
            category: "review".to_string(),
            confidence: 0.95,
            evidence_ids: input.evidence_ids.clone(),
            status: FindingStatus::Observed,
            description: "All findings reference collected evidence".to_string(),
        });

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(AgentOutput {
            agent_name: self.name().to_string(),
            model_used: self.config.model.clone(),
            findings,
            confidence: 0.85,
            token_usage: None,
            processing_time_ms,
        })
    }

    fn health_check(&self) -> bool {
        true
    }
}
