//! Dynamic analysis engine: coordinates VM execution and guest monitoring.
//!
//! NOTE: Actual dynamic execution requires QEMU/KVM on dedicated sandbox
//! workers. This crate defines the dynamic analysis interface with the QEMU
//! integration point documented.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A dynamic analysis session result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicAnalysisResult {
    pub session_id: Uuid,
    pub sample_id: String,
    pub guest_os: String,
    pub duration_seconds: u64,
    pub process_events: Vec<ProcessEvent>,
    pub filesystem_events: Vec<FilesystemEvent>,
    pub registry_events: Vec<RegistryEvent>,
    pub network_events: Vec<NetworkEvent>,
    pub memory_artifacts: Vec<MemoryArtifact>,
    pub iocs: Vec<Ioc>,
}

/// A process execution event from a guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEvent {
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

/// A filesystem event from a guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemEvent {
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

/// A registry event from a Windows guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEvent {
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

/// A network event from a guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkEvent {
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

/// A memory artifact collected from a guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryArtifact {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub artifact_type: String,
    pub size_bytes: u64,
    pub hash: String,
    pub description: String,
}

/// An indicator of compromise extracted from dynamic analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ioc {
    pub ioc_type: IocType,
    pub value: String,
    pub source: String,
    pub confidence: f64,
}

/// IOC type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IocType {
    File,
    Registry,
    Network,
    Mutex,
    Service,
}

/// Dynamic analysis orchestrator.
pub struct DynamicAnalyzer {
    vm_manager: std::sync::Arc<dyn detonai_vm_manager::VmManager>,
}

impl DynamicAnalyzer {
    pub fn new(vm_manager: std::sync::Arc<dyn detonai_vm_manager::VmManager>) -> Self {
        Self { vm_manager }
    }

    /// Run a dynamic analysis session for a sample in a sandbox VM.
    pub async fn run(
        &self,
        session_id: Uuid,
        sample_id: &str,
        config: &detonai_vm_manager::VmConfig,
    ) -> anyhow::Result<DynamicAnalysisResult> {
        let vm = self.vm_manager.launch(config).await?;

        // QEMU integration point: monitor guest via Sysmon/ETW (Windows)
        // or eBPF (Linux), collect events into normalized schemas.
        let _ = vm;

        Ok(DynamicAnalysisResult {
            session_id,
            sample_id: sample_id.to_string(),
            guest_os: format!("{:?}", config.guest_os),
            duration_seconds: 0,
            process_events: Vec::new(),
            filesystem_events: Vec::new(),
            registry_events: Vec::new(),
            network_events: Vec::new(),
            memory_artifacts: Vec::new(),
            iocs: Vec::new(),
        })
    }

    /// Collect memory artifacts from a running VM.
    pub async fn collect_memory(&self, _vm_id: &Uuid) -> anyhow::Result<Vec<MemoryArtifact>> {
        Err(anyhow::anyhow!(
            "QEMU not available — memory collection not implemented"
        ))
    }

    /// Capture network traffic (PCAP) from a VM session.
    pub async fn capture_network(&self, _vm_id: &Uuid) -> anyhow::Result<Vec<u8>> {
        Err(anyhow::anyhow!(
            "QEMU not available — PCAP capture not implemented"
        ))
    }
}
