//! Network Analysis Agent: analyzes DNS requests, IP connections,
//! HTTP/TLS metadata, and potential C2 communication.

use detonai_ai_orchestrator::agent_types::*;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Default)]
pub struct NetworkAnalyst {
    config: AgentConfig,
}

impl NetworkAnalyst {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "network_analyst".to_string(),
                model: "local".to_string(),
                temperature: Some(0.2),
                max_tokens: Some(2048),
                timeout_seconds: 120,
                max_retries: 3,
            },
        }
    }
}

#[async_trait::async_trait]
impl AiAgent for NetworkAnalyst {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let network_events: Vec<serde_json::Value> = input
            .context
            .get("network_events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut findings = Vec::new();
        let mut unique_dests = HashSet::new();
        let mut suspicious_domains = Vec::new();

        for event in &network_events {
            let remote = event
                .get("remote_address")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let port = event
                .get("remote_port")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let action = event.get("action").and_then(|v| v.as_str()).unwrap_or("");

            unique_dests.insert(remote.to_string());

            let suspicious_ports = [4444, 8080, 31337, 12345, 27374, 31338, 6667];
            if suspicious_ports.contains(&(port as u16)) {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: format!("Connection to suspicious port {}", port),
                    category: "suspicious_port".to_string(),
                    confidence: 0.80,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Observed,
                    description: format!("Connection to {}:{} on suspicious port", remote, port),
                });
            }

            if (remote.starts_with("10.")
                || remote.starts_with("172.16.")
                || remote.starts_with("192.168."))
                && action == "Connected"
            {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: "Internal network connection".to_string(),
                    category: "lateral_movement".to_string(),
                    confidence: 0.50,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Observed,
                    description: format!("Connection to internal host {}", remote),
                });
            }

            if remote.contains(".tk")
                || remote.contains(".ml")
                || remote.contains(".ga")
                || remote.contains(".cf")
            {
                suspicious_domains.push(remote.to_string());
            }
        }

        for domain in &suspicious_domains {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: format!("Suspicious domain: {}", domain),
                category: "suspicious_domain".to_string(),
                confidence: 0.75,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!("Connection to free TLD domain {}", domain),
            });
        }

        if unique_dests.len() > 50 {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "High number of unique network destinations".to_string(),
                category: "network_anomaly".to_string(),
                confidence: 0.65,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!(
                    "Sample connected to {} unique destinations",
                    unique_dests.len()
                ),
            });
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(AgentOutput {
            agent_name: self.name().to_string(),
            model_used: self.config.model.clone(),
            findings,
            confidence: 0.75,
            token_usage: None,
            processing_time_ms,
        })
    }

    fn health_check(&self) -> bool {
        true
    }
}
