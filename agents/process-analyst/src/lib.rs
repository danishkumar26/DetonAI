//! Process Analysis Agent: analyzes process trees, parent-child relationships,
//! execution chains, and suspicious process behavior.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct ProcessAnalyst {
    config: AgentConfig,
}

impl ProcessAnalyst {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "process_analyst".to_string(),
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
impl AiAgent for ProcessAnalyst {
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

        let mut findings = Vec::new();
        let mut parent_child_pairs = Vec::new();
        let mut suspicious_processes = Vec::new();

        for event in &process_events {
            let pid = event.get("pid").and_then(|v| v.as_u64()).unwrap_or(0);
            let ppid = event.get("ppid").and_then(|v| v.as_u64()).unwrap_or(0);
            let name = event
                .get("process_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let cmdline = event
                .get("command_line")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let action = event
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");

            parent_child_pairs.push((pid, ppid, name.to_string()));

            let suspicious_names = [
                "cmd.exe",
                "powershell.exe",
                "wscript.exe",
                "cscript.exe",
                "regsvr32.exe",
                "rundll32.exe",
                "mshta.exe",
            ];
            if suspicious_names.contains(&name) {
                suspicious_processes.push((pid, name.to_string(), cmdline.to_string()));
            }

            if action == "Created"
                && (cmdline.contains("-enc") || cmdline.contains("-encodedcommand"))
            {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: "Encoded PowerShell command detected".to_string(),
                    category: "obfuscation".to_string(),
                    confidence: 0.85,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Observed,
                    description: format!("Process {} executed with encoded command", pid),
                });
            }
        }

        for (pid, ppid, name) in &parent_child_pairs {
            if let Some((_, _, parent_name)) =
                parent_child_pairs.iter().find(|(p, _, _)| *p == *ppid)
                && (parent_name.contains("winword.exe") || parent_name.contains("excel.exe"))
                && (name.contains("cmd.exe") || name.contains("powershell.exe"))
            {
                findings.push(Finding {
                    finding_id: Uuid::new_v4(),
                    title: "Office application spawning shell".to_string(),
                    category: "process_anomaly".to_string(),
                    confidence: 0.90,
                    evidence_ids: input.evidence_ids.clone(),
                    status: FindingStatus::Observed,
                    description: format!("Office app spawned {} (PID {})", name, pid),
                });
            }
        }

        for (pid, name, cmdline) in &suspicious_processes {
            findings.push(Finding {
                finding_id: Uuid::new_v4(),
                title: format!("Suspicious process: {}", name),
                category: "suspicious_process".to_string(),
                confidence: 0.70,
                evidence_ids: input.evidence_ids.clone(),
                status: FindingStatus::Observed,
                description: format!("Process {} (PID {}) executed: {}", name, pid, cmdline),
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
