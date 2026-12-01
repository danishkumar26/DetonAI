//! Behavioral Analysis Agent: correlates process, filesystem, registry,
//! and network events to identify attack chains.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct BehaviorAnalyst {
    config: AgentConfig,
}

impl BehaviorAnalyst {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "behavior_analyst".to_string(),
                model: "cloud".to_string(),
                temperature: Some(0.3),
                max_tokens: Some(4096),
                timeout_seconds: 180,
                max_retries: 3,
            },
        }
    }
}

#[async_trait::async_trait]
impl AiAgent for BehaviorAnalyst {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let process_events: Vec<serde_json::Value> = input
            .context
            .get("process_events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let fs_events: Vec<serde_json::Value> = input
            .context
            .get("filesystem_events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let reg_events: Vec<serde_json::Value> = input
            .context
            .get("registry_events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let net_events: Vec<serde_json::Value> = input
            .context
            .get("network_events")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut findings = Vec::new();

        let has_run_key = reg_events.iter().any(|e| {
            e.get("key")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .contains("Run")
        });
        let has_startup = fs_events.iter().any(|e| {
            e.get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .contains("Startup")
        });

        if has_run_key || has_startup {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Persistence mechanism detected".to_string(),
                category: "persistence".to_string(),
                confidence: 0.85,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: "Sample established persistence via Run key or Startup folder"
                    .to_string(),
            });
        }

        let mod_count = fs_events
            .iter()
            .filter(|e| e.get("operation").and_then(|v| v.as_str()).unwrap_or("") == "Modified")
            .count();
        if mod_count > 100 {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Mass file modification detected".to_string(),
                category: "ransomware".to_string(),
                confidence: 0.80,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!(
                    "Sample modified {} files, consistent with ransomware behavior",
                    mod_count
                ),
            });
        }

        let has_virtual_alloc = process_events.iter().any(|e| {
            e.get("command_line")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .contains("VirtualAlloc")
        });
        let has_create_remote_thread = process_events.iter().any(|e| {
            e.get("command_line")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .contains("CreateRemoteThread")
        });

        if has_virtual_alloc && has_create_remote_thread {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Process injection technique detected".to_string(),
                category: "injection".to_string(),
                confidence: 0.85,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description:
                    "Sample uses VirtualAlloc and CreateRemoteThread for process injection"
                        .to_string(),
            });
        }

        let has_network = !net_events.is_empty();
        let has_suspicious_process = process_events.iter().any(|e| {
            let name = e.get("process_name").and_then(|v| v.as_str()).unwrap_or("");
            ["cmd.exe", "powershell.exe"].contains(&name)
        });

        if has_network && has_suspicious_process {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "Suspicious process with network activity".to_string(),
                category: "c2_communication".to_string(),
                confidence: 0.75,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: "Shell process with network connections detected, possible C2"
                    .to_string(),
            });
        }

        if has_run_key {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: "MITRE ATT&CK T1547.001: Registry Run Keys".to_string(),
                category: "mitre_attack".to_string(),
                confidence: 0.90,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: "Boot or Logon Autostart Execution via Registry Run Keys".to_string(),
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
