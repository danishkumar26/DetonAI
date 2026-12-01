//! Reverse Engineering Agent: analyzes decompiled code, suspicious functions,
//! API usage, embedded configurations, and obfuscation indicators.

use detonai_ai_orchestrator::agent_types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct ReverseEng {
    config: AgentConfig,
}

impl ReverseEng {
    pub fn new() -> Self {
        Self {
            config: AgentConfig {
                name: "reverse_engineering".to_string(),
                model: "cloud".to_string(),
                temperature: Some(0.2),
                max_tokens: Some(4096),
                timeout_seconds: 300,
                max_retries: 2,
            },
        }
    }
}

#[async_trait::async_trait]
impl AiAgent for ReverseEng {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &AgentConfig {
        &self.config
    }

    async fn analyze(&self, input: AgentInput) -> anyhow::Result<AgentOutput> {
        let start = std::time::Instant::now();

        let strings = input
            .context
            .get("strings")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let pe_info = input.context.get("pe_info");

        let mut findings = Vec::new();

        // Detect embedded configuration patterns
        let config_patterns = ["config", "settings", "key", "token", "password", "api_key"];
        let strings_clone = strings.clone();
        for s in strings_clone {
            if let Some(str_val) = s.as_str() {
                for pattern in &config_patterns {
                    if str_val.to_lowercase().contains(pattern)
                        && str_val.len() > 8
                        && str_val.len() < 200
                    {
                        findings.push(Finding {
                            finding_id: Uuid::new_v4(),
                            title: format!(
                                "Potential configuration string: {}",
                                &str_val[..64.min(str_val.len())]
                            ),
                            category: "embedded_config".to_string(),
                            confidence: 0.40,
                            evidence_ids: input.evidence_ids.clone(),
                            status: FindingStatus::Hypothesis,
                            description: format!(
                                "String '{}' may contain embedded configuration",
                                str_val
                            ),
                        });
                        break;
                    }
                }
            }
        }

        // Detect obfuscation indicators
        let obfuscation_indicators = [
            "xor", "base64", "decode", "encrypt", "decrypt", "rc4", "aes",
        ];
        for s in strings {
            if let Some(str_val) = s.as_str() {
                let lower = str_val.to_lowercase();
                for indicator in &obfuscation_indicators {
                    if lower.contains(indicator) && str_val.len() > 4 {
                        findings.push(Finding {
                            finding_id: Uuid::new_v4(),
                            title: format!("Obfuscation indicator: {}", indicator),
                            category: "obfuscation".to_string(),
                            confidence: 0.45,
                            evidence_ids: input.evidence_ids.clone(),
                            status: FindingStatus::Hypothesis,
                            description: format!(
                                "String references '{}', possible obfuscation",
                                indicator
                            ),
                        });
                        break;
                    }
                }
            }
        }

        // Analyze PE exports and imports for suspicious API usage
        if let Some(pe) = pe_info
            && let Some(imports) = pe.get("imports").and_then(|v| v.as_array())
        {
            let crypto_apis = [
                "CryptEncrypt",
                "CryptDecrypt",
                "BCryptEncrypt",
                "BCryptDecrypt",
            ];
            for imp in imports {
                if let Some(name) = imp.as_str()
                    && crypto_apis.contains(&name)
                {
                    findings.push(Finding {
                        finding_id: Uuid::new_v4(),
                        title: format!("Cryptographic API usage: {}", name),
                        category: "crypto_api".to_string(),
                        confidence: 0.55,
                        evidence_ids: input.evidence_ids.clone(),
                        status: FindingStatus::Observed,
                        description: format!("Sample uses Windows CryptoAPI function {}", name),
                    });
                }
            }
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(AgentOutput {
            agent_name: self.name().to_string(),
            model_used: self.config.model.clone(),
            findings,
            confidence: 0.60,
            token_usage: None,
            processing_time_ms,
        })
    }

    fn health_check(&self) -> bool {
        true
    }
}
