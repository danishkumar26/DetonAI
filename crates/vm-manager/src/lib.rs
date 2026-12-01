//! VM manager: QEMU/KVM guest lifecycle management interface.
//!
//! NOTE: QEMU/KVM is not installed in this development environment. This crate
//! defines the VM lifecycle interface with documented integration points.
//! Actual QEMU/KVM execution requires dedicated Linux worker hosts with KVM
//! support (see docs/installation.md).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

/// A sandbox VM instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmInstance {
    pub id: Uuid,
    pub session_id: Uuid,
    pub guest_os: GuestOs,
    pub state: VmState,
    pub memory_mb: u32,
    pub cpu_cores: u32,
    pub disk_gb: u32,
    pub network_mode: NetworkMode,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub vnc_port: Option<u16>,
    pub pid: Option<u32>,
}

/// Guest operating system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GuestOs {
    Windows10,
    Windows11,
    Ubuntu2204,
    Debian12,
    Custom(String),
}

/// VM lifecycle state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VmState {
    Pending,
    Running,
    Paused,
    Stopped,
    Error(String),
}

/// Network mode for the VM.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NetworkMode {
    Offline,
    Simulated,
    ControlledResearch,
}

/// VM configuration for launching a sandbox.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmConfig {
    pub session_id: Uuid,
    pub guest_os: GuestOs,
    pub memory_mb: u32,
    pub cpu_cores: u32,
    pub disk_gb: u32,
    pub network_mode: NetworkMode,
    pub snapshot_name: Option<String>,
    pub iso_path: Option<PathBuf>,
}

/// Snapshot of a clean VM state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmSnapshot {
    pub name: String,
    pub guest_os: GuestOs,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub path: PathBuf,
}

/// VM manager trait — defines the sandbox lifecycle interface.
#[async_trait::async_trait]
pub trait VmManager: Send + Sync {
    /// Launch a new VM from a clean snapshot.
    async fn launch(&self, config: &VmConfig) -> anyhow::Result<VmInstance>;

    /// Stop a running VM.
    async fn stop(&self, vm_id: &Uuid) -> anyhow::Result<()>;

    /// Pause a running VM.
    async fn pause(&self, vm_id: &Uuid) -> anyhow::Result<()>;

    /// Resume a paused VM.
    async fn resume(&self, vm_id: &Uuid) -> anyhow::Result<()>;

    /// Get the current state of a VM.
    async fn state(&self, vm_id: &Uuid) -> anyhow::Result<VmState>;

    /// Get VNC/WebSocket port for a running VM.
    async fn vnc_port(&self, vm_id: &Uuid) -> anyhow::Result<Option<u16>>;

    /// Create a clean snapshot from a VM.
    async fn snapshot(&self, vm_id: &Uuid, name: &str) -> anyhow::Result<VmSnapshot>;

    /// Restore a VM to a snapshot.
    async fn restore(&self, vm_id: &Uuid, snapshot: &str) -> anyhow::Result<()>;

    /// Destroy a VM and clean up resources.
    async fn destroy(&self, vm_id: &Uuid) -> anyhow::Result<()>;

    /// List all VM instances.
    async fn list(&self) -> anyhow::Result<Vec<VmInstance>>;
}

/// Default VM manager implementation (stub — QEMU integration point).
pub struct DefaultVmManager {
    vms: tokio::sync::RwLock<HashMap<Uuid, VmInstance>>,
}

impl DefaultVmManager {
    pub fn new() -> Self {
        Self {
            vms: tokio::sync::RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait::async_trait]
impl VmManager for DefaultVmManager {
    async fn launch(&self, config: &VmConfig) -> anyhow::Result<VmInstance> {
        // QEMU integration point: spawn QEMU process with KVM acceleration,
        // restricted devices, no host mounts, bounded resources.
        let id = Uuid::new_v4();
        let vm = VmInstance {
            id,
            session_id: config.session_id,
            guest_os: config.guest_os.clone(),
            state: VmState::Pending,
            memory_mb: config.memory_mb,
            cpu_cores: config.cpu_cores,
            disk_gb: config.disk_gb,
            network_mode: config.network_mode.clone(),
            created_at: chrono::Utc::now(),
            vnc_port: None,
            pid: None,
        };
        self.vms.write().await.insert(id, vm.clone());
        Ok(vm)
    }

    async fn stop(&self, vm_id: &Uuid) -> anyhow::Result<()> {
        self.vms.write().await.remove(vm_id);
        Ok(())
    }

    async fn pause(&self, _vm_id: &Uuid) -> anyhow::Result<()> {
        Err(anyhow::anyhow!(
            "QEMU not available — pause not implemented"
        ))
    }

    async fn resume(&self, _vm_id: &Uuid) -> anyhow::Result<()> {
        Err(anyhow::anyhow!(
            "QEMU not available — resume not implemented"
        ))
    }

    async fn state(&self, vm_id: &Uuid) -> anyhow::Result<VmState> {
        Ok(self
            .vms
            .read()
            .await
            .get(vm_id)
            .map(|v| v.state.clone())
            .unwrap_or(VmState::Error("not found".to_string())))
    }

    async fn vnc_port(&self, _vm_id: &Uuid) -> anyhow::Result<Option<u16>> {
        Ok(None)
    }

    async fn snapshot(&self, _vm_id: &Uuid, _name: &str) -> anyhow::Result<VmSnapshot> {
        Err(anyhow::anyhow!(
            "QEMU not available — snapshot not implemented"
        ))
    }

    async fn restore(&self, _vm_id: &Uuid, _snapshot: &str) -> anyhow::Result<()> {
        Err(anyhow::anyhow!(
            "QEMU not available — restore not implemented"
        ))
    }

    async fn destroy(&self, vm_id: &Uuid) -> anyhow::Result<()> {
        self.vms.write().await.remove(vm_id);
        Ok(())
    }

    async fn list(&self) -> anyhow::Result<Vec<VmInstance>> {
        Ok(self.vms.read().await.values().cloned().collect())
    }
}

impl Default for DefaultVmManager {
    fn default() -> Self {
        Self::new()
    }
}
