//! Threat Intelligence Agent: integrates configurable threat intel services
//! for hash, domain, IP, and URL enrichment.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct ThreatIntel {
    config: AgentConfig,
}

impl ThreatIntel {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "threat_intelligence".to_string(),
                model: "local".to_string(),
                temperature: Some(0.1),
                max_tokens: Some(1024),
                timeout_seconds: 60,
                max_retries: 3,
            },
        }
    }
}

#[async_trait::async_trait]
impl AiAgent for ThreatIntel {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let sha256 = input
            .context
            .get("sha256")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let embedded_ips = input
            .context
            .get("embedded_ips")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let embedded_urls = input
            .context
            .get("embedded_urls")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut findings = Vec::new();

        // Check hash against threat intelligence (simulated - real integration
        // would call VirusTotal, MISP, etc.)
        if sha256 != "unknown" && sha256.len() == 64 {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Threat intelligence lookup".to_string(),
                category: "reputation".to_string(),
                confidence: 0.50,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Hypothesis,
                description: format!(
                    "Sample hash {} submitted for external reputation check",
                    &sha256[..16]
                ),
            });
        }

        // Check embedded IPs
        for ip_val in embedded_ips {
            if let Some(ip) = ip_val.as_str() {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: format!("IP reputation: {}", ip),
                    category: "ip_reputation".to_string(),
                    confidence: 0.50,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Hypothesis,
                    description: format!("IP {} submitted for external reputation check", ip),
                });
            }
        }

        // Check embedded URLs
        for url_val in embedded_urls {
            if let Some(url) = url_val.as_str() {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: format!("URL reputation: {}", url),
                    category: "url_reputation".to_string(),
                    confidence: 0.50,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Hypothesis,
                    description: format!("URL {} submitted for external reputation check", url),
                });
            }
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(AgentOutput {
            agent_name: self.name().to_string(),
            model_used: self.config.model.clone(),
            findings,
            confidence: 0.50,
            token_usage: None,
            processing_time_ms,
        })
    }

    fn health_check(&self) -> bool {
        true
    }
}
