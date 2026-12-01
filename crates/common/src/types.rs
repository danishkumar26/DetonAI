use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// A submitted file sample awaiting or undergoing analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sample {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub object_id: String,
    pub filename: String,
    pub mime_type: Option<String>,
    pub size_bytes: u64,
    pub sha256: String,
    pub sha512: String,
    pub created_at: DateTime<Utc>,
}

/// An analysis job for a sample.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub id: Uuid,
    pub sample_id: Uuid,
    pub status: AnalysisStatus,
    pub profile: AnalysisProfile,
    pub guest_os: Option<String>,
    pub network_mode: NetworkMode,
    pub timeout_seconds: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AnalysisStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AnalysisProfile {
    StaticOnly,
    DynamicOnly,
    StaticAndDynamic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NetworkMode {
    Offline,
    Simulated,
    ControlledResearch,
}

impl Default for NetworkMode {
    fn default() -> Self {
        NetworkMode::Offline
    }
}

/// A normalized analysis event from a guest or static analyzer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub event_type: String,
    pub source: String,
    pub timestamp: DateTime<Utc>,
    pub payload: serde_json::Value,
}

/// A verdict for an analysis.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Verdict {
    Malicious,
    Suspicious,
    Benign,
    Unknown,
    Failed,
}

impl Default for Verdict {
    fn default() -> Self {
        Verdict::Unknown
    }
}

impl Sample {
    pub fn new(tenant_id: Uuid, object_id: String, filename: String, mime_type: Option<String>, size_bytes: u64, sha256: String, sha512: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            object_id,
            filename,
            mime_type,
            size_bytes,
            sha256,
            sha512,
            created_at: Utc::now(),
        }
    }
}
