use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::{
    io::AsyncWriteExt,
    process::ChildStdin,
    sync::{Mutex, RwLock, mpsc, oneshot},
    time::timeout,
};
use uuid::Uuid;

use crate::{
    config::ZWaveConfig,
    domain::{
        CapabilityKind, CapabilityValue, RestoreZWaveNetworkInput, ZWaveBackupStatus,
        ZWaveControllerState, ZWaveControllerStatus, ZWaveNetworkBackup, ZWaveOperationInput,
    },
    integrations::ObservedCapability,
};

mod capability_classification;
mod capability_codec;
mod driver;
mod events;
use capability_codec::{RawValue, RawValueId, capability_value_to_json, map_value, target_key};
pub use driver::supervise;
pub(crate) use events::RuntimeEvent as ZWaveRuntimeEvent;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const RESTORE_CONFIRMATION: &str = "RESTORE Z-WAVE NETWORK";
const BACKUP_FORMAT: &str = "haven-zwave-nvm-v1";
type PendingRequests = HashMap<Uuid, oneshot::Sender<Result<Value, String>>>;

#[derive(Debug, Clone)]
pub struct ZWaveObservationBatch {
    pub address: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Clone)]
pub struct ZWaveService {
    status: Arc<RwLock<ZWaveControllerStatus>>,
    writer: Arc<Mutex<Option<ChildStdin>>>,
    pending: Arc<Mutex<PendingRequests>>,
    targets: Arc<RwLock<HashMap<String, ZWaveTarget>>>,
    observations: mpsc::UnboundedSender<ZWaveRuntimeEvent>,
    node_addresses: Arc<RwLock<HashMap<u16, HashSet<String>>>>,
    active_config: Arc<RwLock<ZWaveConfig>>,
    generation: Arc<AtomicU64>,
}

#[derive(Debug, Clone)]
struct ZWaveTarget {
    node_id: u16,
    value_id: RawValueId,
}

#[derive(Debug, Error)]
pub enum ZWaveError {
    #[error("the Z-Wave controller is not ready")]
    Unavailable,
    #[error("invalid Z-Wave operation: {0}")]
    InvalidInput(String),
    #[error("Z-Wave driver error: {0}")]
    Driver(String),
    #[error("Z-Wave backup error: {0}")]
    Backup(String),
}

impl ZWaveService {
    pub fn new(
        config: &ZWaveConfig,
        observations: mpsc::UnboundedSender<ZWaveRuntimeEvent>,
    ) -> Self {
        Self {
            status: Arc::new(RwLock::new(status_for_config(config))),
            writer: Arc::new(Mutex::new(None)),
            pending: Arc::new(Mutex::new(HashMap::new())),
            targets: Arc::new(RwLock::new(HashMap::new())),
            observations,
            node_addresses: Arc::new(RwLock::new(HashMap::new())),
            active_config: Arc::new(RwLock::new(config.clone())),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn status(&self) -> ZWaveControllerStatus {
        self.status.read().await.clone()
    }

    pub async fn command(
        &self,
        address: &str,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), ZWaveError> {
        let target = self
            .targets
            .read()
            .await
            .get(&target_key(address, &kind))
            .cloned()
            .ok_or_else(|| ZWaveError::InvalidInput("capability is not writable".into()))?;
        self.request(json!({
            "op": "set",
            "node_id": target.node_id,
            "value_id": target.value_id,
            "value": capability_value_to_json(value),
        }))
        .await?;
        Ok(())
    }

    pub async fn operate(
        &self,
        operation: ZWaveOperationInput,
    ) -> Result<ZWaveControllerStatus, ZWaveError> {
        let command = match operation {
            ZWaveOperationInput::StartInclusion { pin } => {
                if pin.as_ref().is_some_and(|pin| !is_valid_pin(pin)) {
                    return Err(ZWaveError::InvalidInput(
                        "the S2 PIN must contain exactly five digits".into(),
                    ));
                }
                json!({"op":"include", "pin":pin})
            }
            ZWaveOperationInput::StartExclusion => json!({"op":"exclude"}),
            ZWaveOperationInput::Stop => json!({"op":"stop_operation"}),
            ZWaveOperationInput::ProvisionSmartstart { qr_code } => {
                let code = qr_code.trim();
                if code.len() < 20 || code.len() > 512 {
                    return Err(ZWaveError::InvalidInput(
                        "invalid SmartStart QR code".into(),
                    ));
                }
                json!({"op":"provision_smartstart", "qr_code":code})
            }
            ZWaveOperationInput::UnprovisionSmartstart { dsk_or_node_id } => {
                if dsk_or_node_id.trim().is_empty() || dsk_or_node_id.len() > 128 {
                    return Err(ZWaveError::InvalidInput("invalid DSK or node ID".into()));
                }
                json!({"op":"unprovision_smartstart", "dsk_or_node_id":dsk_or_node_id})
            }
            ZWaveOperationInput::Heal => json!({"op":"heal"}),
            ZWaveOperationInput::Ping { node_id } => json!({"op":"ping", "node_id":node_id}),
            ZWaveOperationInput::RefreshNode { node_id } => {
                json!({"op":"refresh_node", "node_id":node_id})
            }
        };
        self.request(command).await?;
        Ok(self.status().await)
    }

    pub async fn create_backup(&self) -> Result<ZWaveBackupStatus, ZWaveError> {
        let result = self.request(json!({"op":"backup"})).await?;
        let data_base64 = result
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| ZWaveError::Backup("driver returned no NVM data".into()))?
            .to_owned();
        let bytes = BASE64
            .decode(&data_base64)
            .map_err(|error| ZWaveError::Backup(error.to_string()))?;
        if bytes.is_empty() || bytes.len() > 16 * 1024 * 1024 {
            return Err(ZWaveError::Backup("NVM backup size is invalid".into()));
        }
        let status = self.status().await;
        let backup = ZWaveNetworkBackup {
            format: BACKUP_FORMAT.into(),
            created_at: Utc::now(),
            driver_version: status.driver_version,
            data_base64,
            checksum: hex::encode(Sha256::digest(&bytes)),
        };
        let path = PathBuf::from(&self.active_config.read().await.network_backup);
        persist_backup(&path, &backup).await?;
        self.status.write().await.backup_available = true;
        Ok(backup_status(&path).await)
    }

    pub async fn backup_status(&self) -> ZWaveBackupStatus {
        let path = PathBuf::from(&self.active_config.read().await.network_backup);
        backup_status(&path).await
    }

    pub async fn export_backup(&self) -> Result<ZWaveNetworkBackup, ZWaveError> {
        let path = PathBuf::from(&self.active_config.read().await.network_backup);
        load_backup(&path).await
    }

    pub async fn restore_backup(
        &self,
        input: RestoreZWaveNetworkInput,
    ) -> Result<ZWaveControllerStatus, ZWaveError> {
        if input.confirmation != RESTORE_CONFIRMATION {
            return Err(ZWaveError::InvalidInput(format!(
                "type {RESTORE_CONFIRMATION} to restore controller NVM"
            )));
        }
        validate_backup(&input.backup)?;
        self.request(json!({"op":"restore", "data":input.backup.data_base64}))
            .await?;
        let path = PathBuf::from(&self.active_config.read().await.network_backup);
        persist_backup(&path, &input.backup).await?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(self.status().await)
    }

    async fn request(&self, mut command: Value) -> Result<Value, ZWaveError> {
        let id = Uuid::new_v4();
        command["id"] = Value::String(id.to_string());
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().await.insert(id, sender);
        let bytes =
            serde_json::to_vec(&command).map_err(|error| ZWaveError::Driver(error.to_string()))?;
        let write_result = async {
            let mut writer = self.writer.lock().await;
            let writer = writer.as_mut().ok_or(ZWaveError::Unavailable)?;
            writer
                .write_all(&bytes)
                .await
                .map_err(|error| ZWaveError::Driver(error.to_string()))?;
            writer
                .write_all(b"\n")
                .await
                .map_err(|error| ZWaveError::Driver(error.to_string()))?;
            writer
                .flush()
                .await
                .map_err(|error| ZWaveError::Driver(error.to_string()))
        }
        .await;
        if let Err(error) = write_result {
            self.pending.lock().await.remove(&id);
            return Err(error);
        }
        timeout(REQUEST_TIMEOUT, receiver)
            .await
            .map_err(|_| ZWaveError::Driver("driver request timed out".into()))?
            .map_err(|_| ZWaveError::Driver("driver stopped before replying".into()))?
            .map_err(ZWaveError::Driver)
    }
}

impl ZWaveService {
    async fn set_disabled(&self, config: &ZWaveConfig) {
        self.mark_all_unavailable().await;
        *self.status.write().await = status_for_config(config);
        *self.writer.lock().await = None;
        self.targets.write().await.clear();
        self.node_addresses.write().await.clear();
    }

    async fn set_error(&self, detail: &str) {
        let mut status = self.status.write().await;
        status.state = ZWaveControllerState::Error;
        status.detail = detail.to_owned();
    }
}

fn status_for_config(config: &ZWaveConfig) -> ZWaveControllerStatus {
    ZWaveControllerStatus {
        enabled: config.enabled,
        state: if config.enabled {
            ZWaveControllerState::Starting
        } else {
            ZWaveControllerState::Disabled
        },
        serial_port: config.serial_port.clone(),
        driver_version: None,
        home_id: None,
        controller_node_id: None,
        nodes: Vec::new(),
        backup_available: Path::new(&config.network_backup).exists(),
        detail: if config.enabled {
            "Waiting for the local Z-Wave radio driver to start.".into()
        } else {
            "Enable Z-Wave in Settings after connecting a compatible USB controller.".into()
        },
    }
}

fn is_valid_pin(pin: &str) -> bool {
    pin.len() == 5 && pin.chars().all(|character| character.is_ascii_digit())
}

async fn persist_backup(path: &Path, backup: &ZWaveNetworkBackup) -> Result<(), ZWaveError> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| ZWaveError::Backup(error.to_string()))?;
    }
    let data =
        serde_json::to_vec_pretty(backup).map_err(|error| ZWaveError::Backup(error.to_string()))?;
    let temporary = path.with_extension("tmp");
    tokio::fs::write(&temporary, data)
        .await
        .map_err(|error| ZWaveError::Backup(error.to_string()))?;
    tokio::fs::rename(&temporary, path)
        .await
        .map_err(|error| ZWaveError::Backup(error.to_string()))
}

async fn load_backup(path: &Path) -> Result<ZWaveNetworkBackup, ZWaveError> {
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| ZWaveError::Backup(error.to_string()))?;
    let backup: ZWaveNetworkBackup =
        serde_json::from_slice(&bytes).map_err(|error| ZWaveError::Backup(error.to_string()))?;
    validate_backup(&backup)?;
    Ok(backup)
}

fn validate_backup(backup: &ZWaveNetworkBackup) -> Result<(), ZWaveError> {
    if backup.format != BACKUP_FORMAT {
        return Err(ZWaveError::Backup("unsupported backup format".into()));
    }
    let bytes = BASE64
        .decode(&backup.data_base64)
        .map_err(|error| ZWaveError::Backup(error.to_string()))?;
    if bytes.is_empty()
        || bytes.len() > 16 * 1024 * 1024
        || hex::encode(Sha256::digest(&bytes)) != backup.checksum
    {
        return Err(ZWaveError::Backup(
            "backup checksum or size is invalid".into(),
        ));
    }
    Ok(())
}

async fn backup_status(path: &Path) -> ZWaveBackupStatus {
    match tokio::fs::metadata(path).await {
        Ok(metadata) => ZWaveBackupStatus {
            available: true,
            created_at: metadata.modified().ok().map(DateTime::<Utc>::from),
            bytes: Some(metadata.len()),
        },
        Err(_) => ZWaveBackupStatus {
            available: false,
            created_at: None,
            bytes: None,
        },
    }
}

#[derive(Debug, Clone, Deserialize)]
struct RawReady {
    driver_version: Option<String>,
    home_id: Option<u32>,
    controller_node_id: Option<u16>,
    nodes: Vec<RawNode>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawValueUpdate {
    node: RawNode,
    #[serde(flatten)]
    value: RawValue,
}

#[derive(Debug, Clone, Deserialize)]
struct RawNode {
    node_id: u16,
    name: String,
    manufacturer: Option<String>,
    model: Option<String>,
    firmware_version: Option<String>,
    ready: bool,
    highest_security_class: Option<i16>,
    #[serde(default)]
    values: Vec<RawValue>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_s2_pin_and_backup_integrity() {
        assert!(is_valid_pin("12345"));
        assert!(!is_valid_pin("1234"));
        let bytes = b"controller nvm";
        let backup = ZWaveNetworkBackup {
            format: BACKUP_FORMAT.into(),
            created_at: Utc::now(),
            driver_version: Some("test".into()),
            data_base64: BASE64.encode(bytes),
            checksum: hex::encode(Sha256::digest(bytes)),
        };
        assert!(validate_backup(&backup).is_ok());
        let mut corrupt = backup;
        corrupt.checksum = "00".repeat(32);
        assert!(validate_backup(&corrupt).is_err());
    }
}
