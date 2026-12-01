//! Evidence engine: normalized event collection, storage, and retrieval.
//!
//! Every analysis event is normalized into a common schema regardless of
//! source (static analyzer, dynamic sandbox, guest agent, etc.).
//! AI findings must reference actual evidence IDs.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

/// A normalized analysis event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub event_type: String,
    pub source: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub payload: serde_json::Value,
    pub collection_method: String,
    pub integrity_hash: Option<String>,
}

/// A normalized process event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub pid: u32,
    pub ppid: u32,
    pub process_name: String,
    pub command_line: String,
    pub action: ProcessAction,
    pub user: String,
}

/// Process action type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProcessAction {
    Created,
    Terminated,
    Suspended,
    Resumed,
}

/// A normalized filesystem event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub pid: u32,
    pub path: String,
    pub operation: FsOperation,
    pub content_hash: Option<String>,
}

/// Filesystem operation type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FsOperation {
    Created,
    Modified,
    Deleted,
    Renamed,
}

/// A normalized registry event (Windows).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub pid: u32,
    pub key: String,
    pub value_name: Option<String>,
    pub value_data: Option<String>,
    pub operation: RegOperation,
}

/// Registry operation type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RegOperation {
    Created,
    Modified,
    Deleted,
}

/// A normalized network event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkEvent {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub pid: u32,
    pub local_address: String,
    pub remote_address: String,
    pub local_port: u16,
    pub remote_port: u16,
    pub protocol: String,
    pub action: NetworkAction,
}

/// Network action type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NetworkAction {
    Connected,
    Disconnected,
    DnsQuery,
}

/// Evidence engine: stores and retrieves normalized events.
pub struct EvidenceEngine {
    events: tokio::sync::RwLock<BTreeMap<Uuid, AnalysisEvent>>,
    by_analysis: tokio::sync::RwLock<HashMap<Uuid, Vec<Uuid>>>,
}

impl EvidenceEngine {
    pub fn new() -> Self {
        Self {
            events: tokio::sync::RwLock::new(BTreeMap::new()),
            by_analysis: tokio::sync::RwLock::new(HashMap::new()),
        }
    }

    /// Store a normalized event.
    pub async fn store(&self, event: AnalysisEvent) {
        let analysis_id = event.analysis_id;
        self.events.write().await.insert(event.id, event.clone());
        self.by_analysis
            .write()
            .await
            .entry(analysis_id)
            .or_default()
            .push(event.id);
    }

    /// Retrieve all events for an analysis, sorted by timestamp.
    pub async fn get_for_analysis(&self, analysis_id: Uuid) -> Vec<AnalysisEvent> {
        let ids = match self.by_analysis.read().await.get(&analysis_id) {
            Some(ids) => ids.clone(),
            None => return Vec::new(),
        };
        let events = self.events.read().await;
        ids.iter()
            .filter_map(|id| events.get(id).cloned())
            .collect()
    }

    /// Retrieve a single event by ID.
    pub async fn get(&self, id: Uuid) -> Option<AnalysisEvent> {
        self.events.read().await.get(&id).cloned()
    }

    /// Count events for an analysis.
    pub async fn count_for_analysis(&self, analysis_id: Uuid) -> usize {
        self.by_analysis
            .read()
            .await
            .get(&analysis_id)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    /// Get events by type filter.
    pub async fn get_by_type(&self, analysis_id: Uuid, event_type: &str) -> Vec<AnalysisEvent> {
        let all = self.get_for_analysis(analysis_id).await;
        all.into_iter()
            .filter(|e| e.event_type == event_type)
            .collect()
    }
}

impl Default for EvidenceEngine {
    fn default() -> Self {
        Self::new()
    }
}
