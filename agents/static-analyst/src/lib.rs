//! Static Analysis Agent: analyzes file metadata, PE/ELF info, strings, YARA matches.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct StaticAnalyst {
    config: AgentConfig,
}

impl StaticAnalyst {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "static_analyst".to_string(),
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
impl AiAgent for StaticAnalyst {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let file_type = input
            .context
            .get("file_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let _sha256 = input
            .context
            .get("sha256")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let entropy = input
            .context
            .get("entropy")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let pe_info = input.context.get("pe_info");
        let yara_matches = input
            .context
            .get("yara_matches")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut findings = Vec::new();

        if entropy > 7.0 {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "High entropy detected".to_string(),
                category: "packing_or_encryption".to_string(),
                confidence: 0.75,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!(
                    "File entropy {:.2} suggests packed or encrypted content",
                    entropy
                ),
            });
        }

        for m in &yara_matches {
            let rule_name = m
                .get("rule_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: format!("YARA match: {}", rule_name),
                category: "yara_match".to_string(),
                confidence: 0.90,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!("YARA rule '{}' matched the sample", rule_name),
            });
        }

        if let Some(pe) = pe_info
            && let Some(imports) = pe.get("imports").and_then(|v| v.as_array())
        {
            let suspicious = [
                "VirtualAlloc",
                "WriteProcessMemory",
                "CreateRemoteThread",
                "SetWindowsHookEx",
            ];
            for imp in imports {
                if let Some(name) = imp.as_str()
                    && suspicious.contains(&name)
                {
                    findings.push(Finding {
                        finding_id: Uuid::new_v4(),
                        title: format!("Suspicious import: {}", name),
                        category: "suspicious_import".to_string(),
                        confidence: 0.60,
                        evidence_ids: input.evidence_ids.clone(),
                        status: FindingStatus::Observed,
                        description: format!(
                            "Sample imports {} which is commonly used in malware",
                            name
                        ),
                    });
                }
            }
        }

        if file_type == "PE" {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Windows PE executable".to_string(),
                category: "file_type".to_string(),
                confidence: 1.0,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: "Sample is a Windows Portable Executable".to_string(),
            });
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(AgentOutput {
            agent_name: self.name().to_string(),
            model_used: self.config.model.clone(),
            findings,
            confidence: 0.80,
            token_usage: None,
            processing_time_ms,
        })
    }

    fn health_check(&self) -> bool {
        true
    }
}
