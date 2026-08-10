use std::{
    collections::{BTreeSet, HashMap, VecDeque},
    fs::File,
    io::Write,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use apis_saltans_coordinator::{
    Attributes, Binding, ColorControl, Coordinator, Device as CoordinatorDeviceEvent, Endpoints,
    Event as CoordinatorEvent, Joining, Level, LocalNode, Network as CoordinatorNetworkEvent,
    OnOff, Ota, OtaImage, ParseImage, Zcl,
};
use apis_saltans_hw::{Driver, core, zdp};
use arc_swap::ArcSwap;
use bytes::Bytes;
use chrono::Utc;
use ezsp::{
    Builder, Client, InitializationParameters, NetworkCredentials, Startup,
    ember::{join::Method, security::initial::Bitmask},
    ezsp::network::InitBitmask,
};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{RwLock, broadcast, mpsc, oneshot},
    task::JoinHandle,
};
use tokio_serial::SerialPortBuilderExt;
use uuid::Uuid;

use crate::{
    config::{Config, ZigbeeConfig},
    domain::{
        CapabilityKind, CapabilityValue, RealtimeEvent, RestoreZigbeeNetworkInput,
        ZigbeeBackupStatus, ZigbeeCommissioningStatus, ZigbeeControllerState, ZigbeeDiagnostics,
        ZigbeeNetworkBackup, ZigbeeOtaState, ZigbeeOtaStatus,
    },
    integrations::{DiscoveredDevice, ObservedCapability},
};

const ACTOR_CAPACITY: usize = 128;
const MIN_COMMISSIONING_SECONDS: u64 = 30;
const MAX_COMMISSIONING_SECONDS: u64 = 254;
const FORM_NETWORK_CONFIRMATION: &str = "CREATE NEW ZIGBEE NETWORK";
const RESTORE_NETWORK_CONFIRMATION: &str = "RESTORE ZIGBEE NETWORK";
const ZIGBEE_ALLIANCE_LINK_KEY: [u8; 16] = *b"ZigBeeAlliance09";
const HOME_AUTOMATION_PROFILE_ID: u16 = 0x0104;
const CONFIGURE_REPORTING_COMMAND_ID: u8 = 0x06;
const COORDINATOR_ENDPOINT: u8 = 1;
const REPORTING_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_OTA_IMAGE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ReportingSpec {
    cluster: u16,
    attribute: u16,
    data_type: u8,
    minimum_interval: u16,
    maximum_interval: u16,
    reportable_change: &'static [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ZigbeeQuirk {
    Aqara,
    Ikea,
    Sonoff,
}

impl ZigbeeQuirk {
    const fn configures_reporting(self) -> bool {
        !matches!(self, Self::Aqara)
    }
}

#[derive(Clone, Debug)]
enum NetworkStartup {
    Create(ZigbeeNetworkBackup),
    Restore(ZigbeeNetworkBackup),
}

#[derive(Debug)]
pub struct ObservationBatch {
    pub address: String,
    pub rssi: Option<i16>,
    pub observations: Vec<ObservedCapability>,
}

enum Command {
    PermitJoin {
        seconds: u8,
        response: oneshot::Sender<Result<chrono::DateTime<Utc>, String>>,
    },
    SetCapability {
        address: String,
        kind: CapabilityKind,
        value: CapabilityValue,
        response: oneshot::Sender<Result<(), String>>,
    },
    StartOta {
        address: String,
        image: Box<OtaImage>,
        image_path: PathBuf,
        status: ZigbeeOtaStatus,
        response: oneshot::Sender<Result<(), String>>,
    },
}

#[derive(Clone)]
struct ZigbeeTarget {
    address: core::FullAddress,
    endpoints: HashMap<u16, core::Endpoint>,
    ota_endpoint: Option<core::Endpoint>,
    quirk: Option<ZigbeeQuirk>,
}

#[derive(Clone)]
pub struct ZigbeeService {
    status: Arc<RwLock<ZigbeeCommissioningStatus>>,
    commands: Arc<RwLock<Option<mpsc::Sender<Command>>>>,
    targets: Arc<RwLock<HashMap<String, ZigbeeTarget>>>,
    network_startup: Arc<tokio::sync::Mutex<Option<NetworkStartup>>>,
    backup_path: Arc<RwLock<PathBuf>>,
    ota_storage: Arc<RwLock<PathBuf>>,
    ota_statuses: Arc<RwLock<HashMap<String, ZigbeeOtaStatus>>>,
    ota_cancellations: Arc<tokio::sync::Mutex<HashMap<String, oneshot::Sender<()>>>>,
    diagnostics: Arc<RwLock<ZigbeeDiagnostics>>,
    realtime: broadcast::Sender<RealtimeEvent>,
}

impl ZigbeeService {
    pub fn new(config: &ZigbeeConfig, realtime: broadcast::Sender<RealtimeEvent>) -> Self {
        Self {
            status: Arc::new(RwLock::new(status_for_config(config))),
            commands: Arc::new(RwLock::new(None)),
            targets: Arc::new(RwLock::new(HashMap::new())),
            network_startup: Arc::new(tokio::sync::Mutex::new(None)),
            backup_path: Arc::new(RwLock::new(PathBuf::from(&config.network_backup))),
            ota_storage: Arc::new(RwLock::new(PathBuf::from(&config.ota_storage))),
            ota_statuses: Arc::new(RwLock::new(HashMap::new())),
            ota_cancellations: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            diagnostics: Arc::new(RwLock::new(ZigbeeDiagnostics {
                controller_state: status_for_config(config).state,
                connected_since: None,
                reconnect_attempts: 0,
                reports_received: 0,
                last_report_at: None,
                commands_succeeded: 0,
                commands_failed: 0,
                last_error: None,
            })),
            realtime,
        }
    }

    pub async fn status(&self) -> ZigbeeCommissioningStatus {
        self.status.read().await.clone()
    }

    pub async fn integration_status(&self) -> String {
        match self.status.read().await.state {
            ZigbeeControllerState::Disabled => "disabled",
            ZigbeeControllerState::Connecting => "connecting",
            ZigbeeControllerState::Ready | ZigbeeControllerState::Commissioning => "connected",
            ZigbeeControllerState::Error => "error",
        }
        .into()
    }

    pub async fn diagnostics(&self) -> ZigbeeDiagnostics {
        let mut diagnostics = self.diagnostics.read().await.clone();
        diagnostics.controller_state = self.status.read().await.state.clone();
        diagnostics
    }

    pub async fn create_network(
        &self,
        confirmation: &str,
    ) -> Result<ZigbeeCommissioningStatus, CreateNetworkError> {
        if confirmation != FORM_NETWORK_CONFIRMATION {
            return Err(CreateNetworkError::ConfirmationRequired);
        }
        let status = self.status.read().await;
        if !status.enabled {
            return Err(CreateNetworkError::Disabled);
        }
        if status.state != ZigbeeControllerState::Error {
            return Err(CreateNetworkError::ControllerNotFailed);
        }
        let channel = status.channel;
        drop(status);
        let backup = new_network_backup(channel);
        let path = self.backup_path.read().await.clone();
        persist_network_backup(path, backup.clone())
            .await
            .map_err(CreateNetworkError::Backup)?;
        *self.network_startup.lock().await = Some(NetworkStartup::Create(backup));
        self.update(|status| {
            status.state = ZigbeeControllerState::Connecting;
            status.detail = "Creating a new encrypted Zigbee network…".into();
        })
        .await;
        Ok(self.status().await)
    }

    async fn take_network_startup(&self) -> Option<NetworkStartup> {
        self.network_startup.lock().await.take()
    }

    pub async fn backup_status(&self) -> ZigbeeBackupStatus {
        match self.load_backup().await {
            Ok(backup) => ZigbeeBackupStatus {
                available: true,
                created_at: Some(backup.created_at),
                network_fingerprint: Some(network_fingerprint(&backup)),
            },
            Err(_) => ZigbeeBackupStatus {
                available: false,
                created_at: None,
                network_fingerprint: None,
            },
        }
    }

    pub async fn export_backup(&self) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
        self.load_backup().await
    }

    pub async fn restore_network(
        &self,
        input: RestoreZigbeeNetworkInput,
    ) -> Result<ZigbeeCommissioningStatus, RestoreNetworkError> {
        if input.confirmation != RESTORE_NETWORK_CONFIRMATION {
            return Err(RestoreNetworkError::ConfirmationRequired);
        }
        let status = self.status.read().await;
        if !status.enabled {
            return Err(RestoreNetworkError::Disabled);
        }
        if matches!(
            status.state,
            ZigbeeControllerState::Connecting | ZigbeeControllerState::Commissioning
        ) {
            return Err(RestoreNetworkError::Busy);
        }
        drop(status);
        validate_network_backup(&input.backup).map_err(RestoreNetworkError::InvalidBackup)?;
        let path = self.backup_path.read().await.clone();
        persist_network_backup(path, input.backup.clone())
            .await
            .map_err(RestoreNetworkError::Storage)?;
        *self.network_startup.lock().await = Some(NetworkStartup::Restore(input.backup));
        self.update(|status| {
            status.state = ZigbeeControllerState::Connecting;
            status.detail = "Restoring the encrypted Zigbee network…".into();
        })
        .await;
        Ok(self.status().await)
    }

    async fn load_backup(&self) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
        let path = self.backup_path.read().await.clone();
        load_network_backup(path).await
    }

    pub async fn ota_status(&self, address: &str) -> ZigbeeOtaStatus {
        self.ota_statuses
            .read()
            .await
            .get(address)
            .cloned()
            .unwrap_or_else(idle_ota_status)
    }

    pub async fn schedule_ota(
        &self,
        address: &str,
        bytes: Vec<u8>,
    ) -> Result<ZigbeeOtaStatus, String> {
        validate_ota_size(bytes.len())?;
        let target = self
            .targets
            .read()
            .await
            .get(address)
            .cloned()
            .ok_or_else(|| "the Zigbee device has not announced since Haven started".to_owned())?;
        if target.ota_endpoint.is_none() {
            return Err("the Zigbee device does not advertise OTA upgrade support".into());
        }
        if self.ota_cancellations.lock().await.contains_key(address) {
            return Err("a firmware update is already active for this device".into());
        }
        let storage = self.ota_storage.read().await.clone();
        let image_path = storage.join(format!("{}.ota", Uuid::new_v4()));
        persist_ota_image(image_path.clone(), bytes).await?;
        let (image, status) = match parse_ota_image(image_path.clone()).await {
            Ok(parsed) => parsed,
            Err(error) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                return Err(error);
            }
        };
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or_else(|| "the Zigbee coordinator is not ready".to_owned())?;
        let (response, result) = oneshot::channel();
        if sender
            .send(Command::StartOta {
                address: address.to_owned(),
                image: Box::new(image),
                image_path: image_path.clone(),
                status: status.clone(),
                response,
            })
            .await
            .is_err()
        {
            let _ = tokio::fs::remove_file(&image_path).await;
            return Err("the Zigbee coordinator stopped".into());
        }
        match result.await {
            Ok(Ok(())) => Ok(status),
            Ok(Err(error)) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                Err(error)
            }
            Err(_) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                Err("the Zigbee coordinator stopped".into())
            }
        }
    }

    pub async fn cancel_ota(&self, address: &str) -> Result<ZigbeeOtaStatus, String> {
        let cancellation = self
            .ota_cancellations
            .lock()
            .await
            .remove(address)
            .ok_or_else(|| "there is no active firmware update for this device".to_owned())?;
        let _ = cancellation.send(());
        Ok(self.ota_status(address).await)
    }

    pub async fn start_commissioning(
        &self,
        duration_seconds: u64,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        if !(MIN_COMMISSIONING_SECONDS..=MAX_COMMISSIONING_SECONDS).contains(&duration_seconds) {
            return Err(StartCommissioningError::InvalidDuration);
        }
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: duration_seconds as u8,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        let expires_at = result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.update(|status| {
            status.state = ZigbeeControllerState::Commissioning;
            status.session_id = Some(Uuid::new_v4());
            status.permit_join_until = Some(expires_at);
            status.detail = "Pairing is open. Put one Zigbee device into pairing mode.".into();
        })
        .await;
        Ok(self.status().await)
    }

    pub async fn stop_commissioning(
        &self,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: 0,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.mark_ready().await;
        Ok(self.status().await)
    }

    pub async fn command(
        &self,
        address: String,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), String> {
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or_else(|| "the Zigbee coordinator is not ready".to_owned())?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::SetCapability {
                address,
                kind,
                value,
                response,
            })
            .await
            .map_err(|_| "the Zigbee coordinator stopped".to_owned())?;
        result
            .await
            .map_err(|_| "the Zigbee coordinator stopped".to_owned())?
    }

    async fn set_commands(&self, commands: Option<mpsc::Sender<Command>>) {
        *self.commands.write().await = commands;
    }

    async fn update(&self, update: impl FnOnce(&mut ZigbeeCommissioningStatus)) {
        let mut status = self.status.write().await;
        update(&mut status);
        drop(status);
        let _ = self.realtime.send(RealtimeEvent::ZigbeeChanged);
    }

    async fn configure(&self, config: &ZigbeeConfig) {
        for (_, cancellation) in self.ota_cancellations.lock().await.drain() {
            let _ = cancellation.send(());
        }
        self.targets.write().await.clear();
        *self.backup_path.write().await = PathBuf::from(&config.network_backup);
        *self.ota_storage.write().await = PathBuf::from(&config.ota_storage);
        if config.enabled {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.reconnect_attempts = diagnostics.reconnect_attempts.saturating_add(1);
        }
        self.update(|status| {
            status.enabled = config.enabled;
            status.transport = display_transport(&config.transport);
            status.channel = config.channel;
            status.session_id = None;
            status.permit_join_until = None;
            if !config.enabled {
                status.state = ZigbeeControllerState::Disabled;
                status.detail = "Native Zigbee is disabled in haven.toml.".into();
            } else {
                status.state = ZigbeeControllerState::Connecting;
                status.detail = "Connecting directly to the Zigbee coordinator…".into();
            }
        })
        .await;
    }

    async fn mark_ready(&self) {
        {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.connected_since.get_or_insert_with(Utc::now);
            diagnostics.last_error = None;
        }
        self.update(|status| {
            status.state = ZigbeeControllerState::Ready;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = "Coordinator connected. Pairing is closed.".into();
        })
        .await;
    }

    async fn mark_error(&self, error: impl std::fmt::Display) {
        let error = error.to_string();
        {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.connected_since = None;
            diagnostics.last_error = Some(error.clone());
        }
        self.set_commands(None).await;
        self.update(|status| {
            status.state = ZigbeeControllerState::Error;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = format!("Coordinator unavailable: {error}");
        })
        .await;
    }

    async fn record_command(&self, result: &Result<(), String>) {
        let mut diagnostics = self.diagnostics.write().await;
        if result.is_ok() {
            diagnostics.commands_succeeded = diagnostics.commands_succeeded.saturating_add(1);
        } else {
            diagnostics.commands_failed = diagnostics.commands_failed.saturating_add(1);
        }
    }

    async fn record_report(&self) {
        let mut diagnostics = self.diagnostics.write().await;
        diagnostics.reports_received = diagnostics.reports_received.saturating_add(1);
        diagnostics.last_report_at = Some(Utc::now());
    }

    async fn mark_network(&self, event: CoordinatorNetworkEvent) {
        match event {
            CoordinatorNetworkEvent::Opened => {
                self.update(|status| {
                    status.state = ZigbeeControllerState::Commissioning;
                })
                .await;
            }
            CoordinatorNetworkEvent::Closed => self.mark_ready().await,
            CoordinatorNetworkEvent::Down => {
                self.update(|status| {
                    status.state = ZigbeeControllerState::Connecting;
                    status.detail = "The Zigbee network is reconnecting…".into();
                })
                .await;
            }
            CoordinatorNetworkEvent::Up => self.mark_ready().await,
            CoordinatorNetworkEvent::Error(error) => self.mark_error(error).await,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartCommissioningError {
    #[error("duration must be between 30 and 254 seconds")]
    InvalidDuration,
    #[error("the Zigbee coordinator is not ready")]
    ControllerUnavailable,
    #[error("the Zigbee coordinator rejected pairing: {0}")]
    Coordinator(String),
}

#[derive(Debug, thiserror::Error)]
pub enum CreateNetworkError {
    #[error("type the required confirmation before creating a Zigbee network")]
    ConfirmationRequired,
    #[error("native Zigbee is disabled")]
    Disabled,
    #[error("a new network can only be created after network startup fails")]
    ControllerNotFailed,
    #[error("could not safeguard the new Zigbee network: {0}")]
    Backup(NetworkBackupError),
}

#[derive(Debug, thiserror::Error)]
pub enum RestoreNetworkError {
    #[error("type the required confirmation before restoring a Zigbee network")]
    ConfirmationRequired,
    #[error("native Zigbee is disabled")]
    Disabled,
    #[error("the coordinator is busy")]
    Busy,
    #[error("invalid Zigbee network backup: {0}")]
    InvalidBackup(String),
    #[error("could not store the Zigbee network backup: {0}")]
    Storage(NetworkBackupError),
}

#[derive(Debug, thiserror::Error)]
pub enum NetworkBackupError {
    #[error("backup file is unavailable: {0}")]
    Io(String),
    #[error("backup file is invalid: {0}")]
    Invalid(String),
}

fn new_network_backup(channel: u8) -> ZigbeeNetworkBackup {
    let mut extended_pan_id: [u8; 8] = rand::random();
    let mut trust_center_eui64: [u8; 8] = rand::random();
    for identifier in [&mut extended_pan_id, &mut trust_center_eui64] {
        identifier[0] = (identifier[0] & !0x01) | 0x02;
    }
    let mut backup = ZigbeeNetworkBackup {
        format: "haven-zigbee-network".into(),
        version: 1,
        created_at: Utc::now(),
        channel,
        extended_pan_id: hex::encode(extended_pan_id),
        pan_id: loop {
            let candidate: u16 = rand::random();
            if candidate != u16::MAX {
                break candidate;
            }
        },
        trust_center_eui64: hex::encode(trust_center_eui64),
        network_key: hex::encode(rand::random::<[u8; 16]>()),
        checksum: String::new(),
    };
    backup.checksum = network_backup_checksum(&backup);
    backup
}

fn network_backup_checksum(backup: &ZigbeeNetworkBackup) -> String {
    let mut digest = Sha256::new();
    digest.update(backup.format.as_bytes());
    digest.update(backup.version.to_le_bytes());
    digest.update(backup.created_at.timestamp_millis().to_le_bytes());
    digest.update([backup.channel]);
    digest.update(backup.extended_pan_id.as_bytes());
    digest.update(backup.pan_id.to_le_bytes());
    digest.update(backup.trust_center_eui64.as_bytes());
    digest.update(backup.network_key.as_bytes());
    hex::encode(digest.finalize())
}

fn network_fingerprint(backup: &ZigbeeNetworkBackup) -> String {
    network_backup_checksum(backup)[..12].to_ascii_uppercase()
}

fn validate_network_backup(backup: &ZigbeeNetworkBackup) -> Result<(), String> {
    if backup.format != "haven-zigbee-network" || backup.version != 1 {
        return Err("unsupported format or version".into());
    }
    if !(11..=26).contains(&backup.channel) || backup.pan_id == u16::MAX {
        return Err("channel or PAN ID is outside the Zigbee range".into());
    }
    decode_backup_bytes::<8>(&backup.extended_pan_id, "extended PAN ID")?;
    decode_backup_bytes::<8>(&backup.trust_center_eui64, "trust-center EUI-64")?;
    decode_backup_bytes::<16>(&backup.network_key, "network key")?;
    if backup.checksum != network_backup_checksum(backup) {
        return Err("checksum does not match the network credentials".into());
    }
    Ok(())
}

fn decode_backup_bytes<const N: usize>(value: &str, label: &str) -> Result<[u8; N], String> {
    let decoded = hex::decode(value).map_err(|_| format!("{label} is not hexadecimal"))?;
    decoded
        .try_into()
        .map_err(|_| format!("{label} must contain exactly {N} bytes"))
}

fn network_credentials(backup: &ZigbeeNetworkBackup) -> Result<NetworkCredentials, String> {
    validate_network_backup(backup)?;
    Ok(NetworkCredentials::new(
        decode_backup_bytes::<8>(&backup.extended_pan_id, "extended PAN ID")?.into(),
        backup.pan_id,
        decode_backup_bytes::<8>(&backup.trust_center_eui64, "trust-center EUI-64")?.into(),
        decode_backup_bytes::<16>(&backup.network_key, "network key")?,
    ))
}

async fn persist_network_backup(
    path: PathBuf,
    backup: ZigbeeNetworkBackup,
) -> Result<(), NetworkBackupError> {
    validate_network_backup(&backup).map_err(NetworkBackupError::Invalid)?;
    let document = serde_json::to_vec_pretty(&backup)
        .map_err(|error| NetworkBackupError::Invalid(error.to_string()))?;
    tokio::task::spawn_blocking(move || persist_network_backup_sync(&path, &document))
        .await
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?
}

fn persist_network_backup_sync(path: &Path, document: &[u8]) -> Result<(), NetworkBackupError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    }
    let temporary = path.with_extension(format!("tmp-{}", Uuid::new_v4()));
    let write_result = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temporary)
            .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
        file.write_all(document)
            .and_then(|()| file.sync_all())
            .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
        std::fs::rename(&temporary, path).map_err(|error| NetworkBackupError::Io(error.to_string()))
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    write_result
}

async fn load_network_backup(path: PathBuf) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
    let document = tokio::fs::read(&path)
        .await
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    let backup: ZigbeeNetworkBackup = serde_json::from_slice(&document)
        .map_err(|error| NetworkBackupError::Invalid(error.to_string()))?;
    validate_network_backup(&backup).map_err(NetworkBackupError::Invalid)?;
    Ok(backup)
}

fn idle_ota_status() -> ZigbeeOtaStatus {
    ZigbeeOtaStatus {
        state: ZigbeeOtaState::Idle,
        description: None,
        manufacturer_code: None,
        image_type: None,
        file_version: None,
        bytes_total: None,
        progress_percent: None,
        detail: "No firmware update is active.".into(),
        updated_at: Utc::now(),
    }
}

fn validate_ota_size(bytes: usize) -> Result<(), String> {
    if bytes < 56 {
        return Err("the OTA image is too small to contain a Zigbee header".into());
    }
    if bytes > MAX_OTA_IMAGE_BYTES {
        return Err("the OTA image exceeds the 64 MiB safety limit".into());
    }
    Ok(())
}

async fn persist_ota_image(path: PathBuf, bytes: Vec<u8>) -> Result<(), String> {
    tokio::task::spawn_blocking(move || persist_network_backup_sync(&path, &bytes))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

async fn parse_ota_image(path: PathBuf) -> Result<(OtaImage, ZigbeeOtaStatus), String> {
    tokio::task::spawn_blocking(move || {
        let image = File::open(&path)
            .map_err(|error| format!("could not open OTA image: {error}"))?
            .parse()
            .map_err(|error| format!("invalid Zigbee OTA image: {error}"))?;
        let id = image.id();
        let description = image.header_string().as_str().trim().to_owned();
        let status = ZigbeeOtaStatus {
            state: ZigbeeOtaState::Offered,
            description: (!description.is_empty()).then_some(description),
            manufacturer_code: Some(id.manufacturer_code()),
            image_type: Some(id.image_type()),
            file_version: Some(id.file_version()),
            bytes_total: u64::try_from(image.len()).ok(),
            progress_percent: None,
            detail:
                "The validated image is offered locally. The device controls when transfer begins."
                    .into(),
            updated_at: Utc::now(),
        };
        Ok((image, status))
    })
    .await
    .map_err(|error| error.to_string())?
}

pub async fn supervise(
    service: ZigbeeService,
    config: Arc<ArcSwap<Config>>,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
) {
    let mut active_config: Option<ZigbeeConfig> = None;
    let mut controller: Option<JoinHandle<Result<(), String>>> = None;
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    loop {
        tick.tick().await;
        let next = config.load().zigbee.clone();
        let network_startup = service.take_network_startup().await;
        let finished = controller.as_ref().is_some_and(JoinHandle::is_finished);
        if active_config.as_ref() == Some(&next) && !finished && network_startup.is_none() {
            continue;
        }
        if let Some(task) = controller.take() {
            if task.is_finished() {
                match task.await {
                    Ok(Ok(())) => service.mark_error("coordinator stopped").await,
                    Ok(Err(error)) => service.mark_error(error).await,
                    Err(error) if !error.is_cancelled() => service.mark_error(error).await,
                    Err(_) => {}
                }
            } else {
                task.abort();
            }
        }
        active_config = Some(next.clone());
        service.set_commands(None).await;
        service.configure(&next).await;
        if next.enabled {
            let runtime_service = service.clone();
            let runtime_discoveries = discoveries.clone();
            let runtime_observations = observations.clone();
            controller = Some(tokio::spawn(async move {
                run_controller(
                    runtime_service,
                    next,
                    runtime_discoveries,
                    runtime_observations,
                    network_startup,
                )
                .await
            }));
        }
    }
}

async fn run_controller(
    service: ZigbeeService,
    config: ZigbeeConfig,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
    network_startup: Option<NetworkStartup>,
) -> Result<(), String> {
    if let Some(address) = config.transport.strip_prefix("tcp://") {
        let stream = tokio::net::TcpStream::connect(address)
            .await
            .map_err(|error| format!("cannot connect to {address}: {error}"))?;
        stream
            .set_nodelay(true)
            .map_err(|error| format!("cannot configure coordinator socket: {error}"))?;
        return run_ash_transport(stream, service, discoveries, observations, network_startup)
            .await;
    }
    if let Some(path) = config.transport.strip_prefix("serial://") {
        let stream = tokio_serial::new(path, config.baud_rate)
            .open_native_async()
            .map_err(|error| format!("cannot open {path}: {error}"))?;
        return run_ash_transport(stream, service, discoveries, observations, network_startup)
            .await;
    }
    Err("transport must start with tcp:// or serial://".into())
}

async fn run_ash_transport<T>(
    transport: T,
    service: ZigbeeService,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
    network_startup: Option<NetworkStartup>,
) -> Result<(), String>
where
    T: AsyncRead + AsyncWrite + Send + Sync + Unpin + 'static,
{
    let (reader, writer) = tokio::io::split(transport);
    let (payload_tx, payload_rx) = mpsc::channel(ACTOR_CAPACITY);
    let (ash_handle, ash_futures) = ashv2::start(reader, writer, payload_tx);
    let mut tasks = TaskSet::default();
    tasks.spawn(ash_futures.transmitter);
    tasks.spawn(ash_futures.receiver);

    let receive = ashv2::ezsp::Receiver::new(payload_rx);
    let (client, ezsp_futures) = Client::run(ash_handle, receive, ACTOR_CAPACITY);
    tasks.spawn(ezsp_futures.transmitter);
    tasks.spawn(ezsp_futures.receiver);

    let (hardware_events, hardware_event_rx) = mpsc::channel(ACTOR_CAPACITY);
    let startup = if let Some(network_startup) = network_startup {
        let backup = match network_startup {
            NetworkStartup::Create(backup) | NetworkStartup::Restore(backup) => backup,
        };
        let credentials = network_credentials(&backup)?;
        Startup::Initialize(InitializationParameters::new(
            credentials,
            ZIGBEE_ALLIANCE_LINK_KEY,
            backup.channel,
            Method::MacAssociation,
            Bitmask::STANDARD_SECURITY_MODE,
        ))
    } else {
        Startup::Resume(InitBitmask::NO_OPTIONS)
    };
    let build = tokio::time::timeout(
        Duration::from_secs(20),
        Builder::new(client)
            .enable_route_discovery()
            .enable_address_discovery()
            .start(startup, coordinator_endpoints(), hardware_events),
    )
    .await
    .map_err(|_| "EZSP startup timed out; the radio may not contain a Zigbee network".to_owned())?
    .map_err(|error| format!("EZSP startup failed: {error}"))?;
    tasks.spawn(build.bridge);
    tasks.spawn(build.event_handler);

    let capacity = NonZeroUsize::new(ACTOR_CAPACITY).ok_or("invalid actor capacity")?;
    let (ncp, actor) = build.ncp.into_actor(capacity);
    tasks.spawn(async move {
        let _driver = actor.await;
    });
    let (events, mut event_rx) = mpsc::channel(ACTOR_CAPACITY);
    let coordinator = Coordinator::start(
        ncp,
        core::node::Descriptor::default(),
        hardware_event_rx,
        events,
    )
    .map_err(|error| format!("coordinator startup failed: {error}"))?;
    let (commands, mut command_rx) = mpsc::channel(16);
    service.set_commands(Some(commands)).await;
    service.mark_ready().await;

    loop {
        tokio::select! {
            command = command_rx.recv() => {
                let Some(command) = command else {
                    return Ok(());
                };
                match command {
                    Command::PermitJoin { seconds, response } => {
                        let requested = Duration::from_secs(u64::from(seconds));
                        let result = coordinator.allow_joining(requested).await
                            .map(|actual| Utc::now() + chrono::Duration::from_std(actual).unwrap_or_default())
                            .map_err(|error| error.to_string());
                        let _ = response.send(result);
                    }
                    Command::SetCapability { address, kind, value, response } => {
                        let result = execute_device_command(&coordinator, &service, &address, kind, value).await;
                        service.record_command(&result).await;
                        let _ = response.send(result);
                    }
                    Command::StartOta { address, image, image_path, status, response } => {
                        let result = start_ota_update(
                            coordinator.clone(),
                            service.clone(),
                            address,
                            *image,
                            image_path,
                            status,
                        ).await;
                        let _ = response.send(result);
                    }
                }
            }
            event = event_rx.recv() => {
                let Some(event) = event else {
                    return Err("coordinator event stream closed".into());
                };
                handle_event(
                    event,
                    &coordinator,
                    &service,
                    &discoveries,
                    &observations,
                )
                .await;
            }
        }
    }
}

async fn handle_event(
    event: CoordinatorEvent,
    coordinator: &Coordinator,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: &mpsc::UnboundedSender<ObservationBatch>,
) {
    match event {
        CoordinatorEvent::Network(event) => service.mark_network(event).await,
        CoordinatorEvent::Device(event) => {
            let address = match event {
                CoordinatorDeviceEvent::Joined(address)
                | CoordinatorDeviceEvent::Announced(address)
                | CoordinatorDeviceEvent::Rejoined { address, .. } => Some(address),
                CoordinatorDeviceEvent::Left(_) | CoordinatorDeviceEvent::KeepAlive(_) => None,
            };
            if let Some(address) = address {
                interview_device(coordinator, address, service, discoveries).await;
            }
        }
        CoordinatorEvent::Zcl { indication } => {
            handle_attribute_report(indication, service, observations).await;
        }
    }
}

async fn handle_attribute_report(
    indication: apis_saltans_hw::aps::apsde::DataIndication<
        apis_saltans_zcl::Frame<apis_saltans_zcl::Cluster>,
        (),
        (),
    >,
    service: &ZigbeeService,
    observations: &mpsc::UnboundedSender<ObservationBatch>,
) {
    use apis_saltans_hw::aps::apsde::Source;
    use apis_saltans_zcl::{Cluster, global};

    let cluster = indication.metadata().cluster_id();
    // EZSP exposes this field as link quality, not RSSI. Do not present a
    // positive LQI value as dBm in the protocol-independent UI.
    let rssi = None;
    let source = indication.metadata().source();
    let target = {
        let targets = service.targets.read().await;
        targets.iter().find_map(|(platform_address, target)| {
            let matches = match source {
                Source::Network { address, .. } => {
                    target.address.short_id().as_u16() == address.as_u16()
                }
                Source::Extended { address, .. } | Source::ExtendedWithoutEndpoint(address) => {
                    target.address.ieee_address() == address
                }
            };
            matches.then(|| (platform_address.clone(), target.quirk))
        })
    };
    let Some((address, quirk)) = target else {
        tracing::debug!(
            ?source,
            cluster,
            "ignored a report from an unknown Zigbee device"
        );
        return;
    };
    let Cluster::Global(global::Command::ReportAttributes(report)) =
        indication.into_parts().1.into_payload()
    else {
        return;
    };
    let decoded = report
        .into_reports()
        .into_vec()
        .into_iter()
        .filter_map(|report| {
            let (attribute, value) = report.into_parts();
            decode_attribute_report_with_quirk(cluster, attribute, &value, quirk)
        })
        .collect::<Vec<_>>();
    if decoded.is_empty() {
        return;
    }
    service.record_report().await;
    if observations
        .send(ObservationBatch {
            address,
            rssi,
            observations: decoded,
        })
        .is_err()
    {
        tracing::warn!("Zigbee observation pipeline stopped");
    }
}

async fn interview_device(
    coordinator: &Coordinator,
    address: core::FullAddress,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) {
    let Ok(descriptors) = coordinator.descriptors(address.short_id()).await else {
        tracing::warn!(%address, "could not interview joined Zigbee device");
        return;
    };
    let endpoints = descriptors
        .values()
        .filter_map(|descriptor| descriptor.as_ref().ok())
        .flatten()
        .flat_map(|descriptor| {
            descriptor
                .input_clusters()
                .iter()
                .map(move |cluster| (*cluster, descriptor.endpoint()))
        })
        .collect::<HashMap<_, _>>();
    let ota_endpoint = descriptors
        .values()
        .filter_map(|descriptor| descriptor.as_ref().ok())
        .flatten()
        .find(|descriptor| descriptor.output_clusters().contains(&0x0019))
        .map(|descriptor| descriptor.endpoint());
    let clusters = descriptors
        .into_values()
        .filter_map(Result::ok)
        .flatten()
        .flat_map(|descriptor| descriptor.input_clusters().to_vec())
        .collect::<BTreeSet<_>>();
    let observations = clusters
        .iter()
        .copied()
        .filter_map(seed_capability_for_cluster)
        .collect::<Vec<_>>();
    let (manufacturer, model) = read_basic_identity(coordinator, address, &endpoints).await;
    let quirk = zigbee_quirk(manufacturer.as_deref(), model.as_deref());
    let ieee = address.ieee_address().to_string();
    let platform_address = format!("zigbee:{ieee}");
    service.targets.write().await.insert(
        platform_address.clone(),
        ZigbeeTarget {
            address,
            endpoints: endpoints.clone(),
            ota_endpoint,
            quirk,
        },
    );
    let short_name = ieee
        .replace(':', "")
        .chars()
        .rev()
        .take(4)
        .collect::<String>();
    let discovered = DiscoveredDevice {
        address: platform_address,
        name: model.clone().unwrap_or_else(|| {
            format!(
                "Zigbee device {}",
                short_name.chars().rev().collect::<String>()
            )
        }),
        protocol: "zigbee".into(),
        manufacturer,
        model,
        last_seen: Utc::now(),
        rssi: None,
        observations,
    };
    let discovered_count = {
        let mut devices = discoveries.write().await;
        devices.retain(|candidate| candidate.address != discovered.address);
        devices.push_front(discovered);
        devices
            .iter()
            .filter(|device| device.protocol == "zigbee")
            .count()
    };
    service
        .update(|status| {
            status.discovered_devices = discovered_count;
            status.detail = "A Zigbee device joined and is ready to be assigned to a room.".into();
        })
        .await;

    let reporting_coordinator = coordinator.clone();
    tokio::spawn(async move {
        configure_device_reporting(&reporting_coordinator, address, endpoints, clusters, quirk)
            .await;
    });
}

async fn start_ota_update(
    coordinator: Coordinator,
    service: ZigbeeService,
    address: String,
    image: OtaImage,
    image_path: PathBuf,
    status: ZigbeeOtaStatus,
) -> Result<(), String> {
    let target = service
        .targets
        .read()
        .await
        .get(&address)
        .cloned()
        .ok_or_else(|| "the Zigbee device is no longer available".to_owned())?;
    let target_endpoint = target
        .ota_endpoint
        .and_then(apis_saltans_hw::aps::apsde::IndividualEndpoint::new)
        .ok_or_else(|| "the Zigbee device does not advertise OTA upgrade support".to_owned())?;
    let source_endpoint = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(
        core::Endpoint::new(COORDINATOR_ENDPOINT),
    )
    .ok_or_else(|| "invalid coordinator OTA endpoint".to_owned())?;
    let (cancel, cancelled) = oneshot::channel();
    service
        .ota_cancellations
        .lock()
        .await
        .insert(address.clone(), cancel);
    service
        .ota_statuses
        .write()
        .await
        .insert(address.clone(), status.clone());
    let _ = service.realtime.send(RealtimeEvent::ZigbeeChanged);

    tokio::spawn(async move {
        let update = coordinator.update(target.address, target_endpoint, source_endpoint, image);
        let outcome = tokio::select! {
            result = update => result.map_err(|error| error.to_string()),
            _ = cancelled => Err("Firmware update cancelled by the owner.".into()),
        };
        service.ota_cancellations.lock().await.remove(&address);
        let mut finished = status;
        finished.updated_at = Utc::now();
        match outcome {
            Ok(()) => {
                finished.state = ZigbeeOtaState::Completed;
                finished.progress_percent = Some(100.0);
                finished.detail = "The device confirmed its firmware update.".into();
            }
            Err(error) if error.contains("cancelled by the owner") => {
                finished.state = ZigbeeOtaState::Cancelled;
                finished.detail = error;
            }
            Err(error) => {
                finished.state = ZigbeeOtaState::Failed;
                finished.detail = error;
            }
        }
        service.ota_statuses.write().await.insert(address, finished);
        let _ = tokio::fs::remove_file(image_path).await;
        let _ = service.realtime.send(RealtimeEvent::ZigbeeChanged);
    });
    Ok(())
}

async fn configure_device_reporting(
    coordinator: &Coordinator,
    address: core::FullAddress,
    endpoints: HashMap<u16, core::Endpoint>,
    clusters: BTreeSet<u16>,
    quirk: Option<ZigbeeQuirk>,
) {
    let coordinator_ieee = match tokio::time::timeout(
        REPORTING_REQUEST_TIMEOUT,
        coordinator.get_ieee_address(),
    )
    .await
    {
        Ok(Ok(address)) => address,
        Ok(Err(error)) => {
            tracing::warn!(%address, %error, "could not read coordinator identity for Zigbee binding");
            return;
        }
        Err(_) => {
            tracing::warn!(%address, "timed out reading coordinator identity for Zigbee binding");
            return;
        }
    };
    let Some(source) = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(
        COORDINATOR_ENDPOINT,
    )) else {
        tracing::error!("configured Zigbee coordinator endpoint is invalid");
        return;
    };
    let Some(network_address) =
        apis_saltans_hw::aps::apsde::NetworkAddress::new(address.short_id().as_u16())
    else {
        tracing::warn!(%address, "joined Zigbee device has an invalid network address");
        return;
    };
    let destination = zdp::Destination::Extended {
        address: coordinator_ieee,
        endpoint: core::Endpoint::new(COORDINATOR_ENDPOINT),
    };
    let mut bound_clusters = BTreeSet::new();

    for spec in reporting_specs(&clusters, quirk) {
        let Some(endpoint) = endpoints.get(&spec.cluster).copied() else {
            continue;
        };
        if bound_clusters.insert((endpoint, spec.cluster)) {
            let Ok(cluster) = core::Cluster::try_from(spec.cluster) else {
                tracing::debug!(%address, cluster = spec.cluster, "cannot bind an unknown Zigbee cluster");
                continue;
            };
            match tokio::time::timeout(
                REPORTING_REQUEST_TIMEOUT,
                coordinator.bind(address, endpoint, cluster, destination),
            )
            .await
            {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::debug!(
                    %address,
                    cluster = spec.cluster,
                    %error,
                    "Zigbee device rejected cluster binding"
                ),
                Err(_) => tracing::debug!(
                    %address,
                    cluster = spec.cluster,
                    "Zigbee cluster binding timed out"
                ),
            }
        }

        if quirk.is_some_and(|quirk| !quirk.configures_reporting()) {
            tracing::debug!(%address, ?quirk, "device quirk uses autonomous attribute reporting");
            continue;
        }

        let frame = configure_reporting_frame(spec);
        let request = apis_saltans_hw::aps::apsde::DataRequest::new(
            apis_saltans_hw::aps::apsde::RequestDestination::Network {
                address: network_address,
                endpoint,
            },
            HOME_AUTOMATION_PROFILE_ID,
            spec.cluster,
            source,
            frame,
        )
        .with_tx_options(apis_saltans_hw::TxOptions::ACKNOWLEDGED_TRANSMISSION);
        match tokio::time::timeout(REPORTING_REQUEST_TIMEOUT, coordinator.transmit(request)).await {
            Ok(Ok(())) => tracing::debug!(
                %address,
                cluster = spec.cluster,
                attribute = spec.attribute,
                "configured Zigbee attribute reporting"
            ),
            Ok(Err(error)) => tracing::debug!(
                %address,
                cluster = spec.cluster,
                attribute = spec.attribute,
                %error,
                "Zigbee reporting configuration was not accepted"
            ),
            Err(_) => tracing::debug!(
                %address,
                cluster = spec.cluster,
                attribute = spec.attribute,
                "Zigbee reporting configuration timed out"
            ),
        }
    }
}

fn configure_reporting_frame(spec: ReportingSpec) -> apis_saltans_zcl::UnsequencedFrame<Bytes> {
    let mut payload = Vec::with_capacity(8 + spec.reportable_change.len());
    // Direction 0 configures reports emitted by this cluster server.
    payload.push(0x00);
    payload.extend_from_slice(&spec.attribute.to_le_bytes());
    payload.push(spec.data_type);
    payload.extend_from_slice(&spec.minimum_interval.to_le_bytes());
    payload.extend_from_slice(&spec.maximum_interval.to_le_bytes());
    payload.extend_from_slice(spec.reportable_change);
    apis_saltans_zcl::UnsequencedFrame::new(
        apis_saltans_zcl::UnsequencedHeader::new(
            apis_saltans_zcl::Scope::Global,
            core::Direction::ClientToServer,
            true,
            None,
            CONFIGURE_REPORTING_COMMAND_ID,
        ),
        Bytes::from(payload),
    )
}

fn reporting_specs(clusters: &BTreeSet<u16>, quirk: Option<ZigbeeQuirk>) -> Vec<ReportingSpec> {
    const SPECS: &[ReportingSpec] = &[
        ReportingSpec {
            cluster: 0x0001,
            attribute: 0x0021,
            data_type: 0x20,
            minimum_interval: 30,
            maximum_interval: 21_600,
            reportable_change: &[2],
        },
        ReportingSpec {
            cluster: 0x0006,
            attribute: 0x0000,
            data_type: 0x10,
            minimum_interval: 0,
            maximum_interval: 300,
            reportable_change: &[],
        },
        ReportingSpec {
            cluster: 0x0008,
            attribute: 0x0000,
            data_type: 0x20,
            minimum_interval: 1,
            maximum_interval: 300,
            reportable_change: &[1],
        },
        ReportingSpec {
            cluster: 0x0300,
            attribute: 0x0007,
            data_type: 0x21,
            minimum_interval: 5,
            maximum_interval: 300,
            reportable_change: &[1, 0],
        },
        ReportingSpec {
            cluster: 0x0400,
            attribute: 0x0000,
            data_type: 0x21,
            minimum_interval: 5,
            maximum_interval: 600,
            reportable_change: &[1, 0],
        },
        ReportingSpec {
            cluster: 0x0402,
            attribute: 0x0000,
            data_type: 0x29,
            minimum_interval: 30,
            maximum_interval: 600,
            reportable_change: &[10, 0],
        },
        ReportingSpec {
            cluster: 0x0403,
            attribute: 0x0000,
            data_type: 0x29,
            minimum_interval: 30,
            maximum_interval: 600,
            reportable_change: &[1, 0],
        },
        ReportingSpec {
            cluster: 0x0405,
            attribute: 0x0000,
            data_type: 0x21,
            minimum_interval: 30,
            maximum_interval: 600,
            reportable_change: &[100, 0],
        },
        ReportingSpec {
            cluster: 0x0406,
            attribute: 0x0000,
            data_type: 0x18,
            minimum_interval: 0,
            maximum_interval: 300,
            reportable_change: &[],
        },
        ReportingSpec {
            cluster: 0x0500,
            attribute: 0x0002,
            data_type: 0x19,
            minimum_interval: 0,
            maximum_interval: 300,
            reportable_change: &[],
        },
        ReportingSpec {
            cluster: 0x0702,
            attribute: 0x0000,
            data_type: 0x25,
            minimum_interval: 5,
            maximum_interval: 300,
            reportable_change: &[1, 0, 0, 0, 0, 0],
        },
        ReportingSpec {
            cluster: 0x0B04,
            attribute: 0x0505,
            data_type: 0x21,
            minimum_interval: 5,
            maximum_interval: 300,
            reportable_change: &[1, 0],
        },
        ReportingSpec {
            cluster: 0x0B04,
            attribute: 0x0508,
            data_type: 0x21,
            minimum_interval: 5,
            maximum_interval: 300,
            reportable_change: &[1, 0],
        },
        ReportingSpec {
            cluster: 0x0B04,
            attribute: 0x050B,
            data_type: 0x29,
            minimum_interval: 5,
            maximum_interval: 300,
            reportable_change: &[1, 0],
        },
    ];
    let mut specs = SPECS
        .iter()
        .copied()
        .filter(|spec| clusters.contains(&spec.cluster))
        .collect::<Vec<_>>();
    for spec in &mut specs {
        match (quirk, spec.cluster, spec.attribute) {
            (Some(ZigbeeQuirk::Sonoff), 0x0402, 0x0000) => {
                spec.minimum_interval = 10;
                spec.maximum_interval = 300;
                spec.reportable_change = &[5, 0];
            }
            (Some(ZigbeeQuirk::Sonoff), 0x0405, 0x0000) => {
                spec.minimum_interval = 10;
                spec.maximum_interval = 300;
                spec.reportable_change = &[50, 0];
            }
            (Some(ZigbeeQuirk::Ikea), 0x0006, 0x0000) => {
                spec.maximum_interval = 60;
            }
            _ => {}
        }
    }
    specs
}

async fn read_basic_identity(
    coordinator: &Coordinator,
    address: core::FullAddress,
    endpoints: &HashMap<u16, core::Endpoint>,
) -> (Option<String>, Option<String>) {
    let Some(endpoint) = endpoints.get(&0x0000).copied() else {
        return (None, None);
    };
    let Some(source) = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(1))
    else {
        return (None, None);
    };
    let device = core::destination::Device::new(address.short_id(), endpoint);
    let Ok(Ok(attributes)) = tokio::time::timeout(
        Duration::from_secs(5),
        coordinator.read(
            device,
            source,
            [
                apis_saltans_zcl::basic::Id::ManufacturerName,
                apis_saltans_zcl::basic::Id::ModelIdentifier,
            ],
        ),
    )
    .await
    else {
        return (None, None);
    };
    let mut manufacturer = None;
    let mut model = None;
    for attribute in attributes.into_vec().into_iter().flatten() {
        match attribute {
            apis_saltans_zcl::basic::Readable::ManufacturerName(value) => {
                manufacturer = value
                    .try_as_str()
                    .ok()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned);
            }
            apis_saltans_zcl::basic::Readable::ModelIdentifier(value) => {
                model = value
                    .try_as_str()
                    .ok()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned);
            }
            _ => {}
        }
    }
    (manufacturer, model)
}

async fn execute_device_command(
    coordinator: &Coordinator,
    service: &ZigbeeService,
    address: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
) -> Result<(), String> {
    let target = service
        .targets
        .read()
        .await
        .get(address)
        .cloned()
        .ok_or_else(|| "the Zigbee device has not announced since Haven started".to_owned())?;
    let source = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(1))
        .ok_or_else(|| "invalid coordinator endpoint".to_owned())?;
    match kind {
        CapabilityKind::Switch | CapabilityKind::Fan => {
            let endpoint = target
                .endpoints
                .get(&0x0006)
                .copied()
                .ok_or_else(|| "the device does not expose an On/Off cluster".to_owned())?;
            let destination =
                core::destination::Device::new(target.address.short_id(), endpoint).into();
            match value.boolean() {
                Some(true) => coordinator.on(destination, source).await,
                Some(false) => coordinator.off(destination, source).await,
                None => return Err("On/Off commands require a boolean value".into()),
            }
            .map_err(|error| error.to_string())
        }
        CapabilityKind::Brightness => {
            let endpoint = target
                .endpoints
                .get(&0x0008)
                .copied()
                .ok_or_else(|| "the device does not expose a Level cluster".to_owned())?;
            let percent = value
                .number()
                .filter(|value| (0.0..=100.0).contains(value))
                .ok_or_else(|| "brightness must be between 0 and 100 percent".to_owned())?;
            let level = (percent * 2.54).round() as u8;
            let transition = core::units::Deciseconds::try_from(3_u16)
                .map_err(|_| "invalid transition duration".to_owned())?;
            let destination =
                core::destination::Device::new(target.address.short_id(), endpoint).into();
            coordinator
                .move_to_level_with_on_off(
                    destination,
                    source,
                    level,
                    transition,
                    apis_saltans_zcl::Options::default(),
                )
                .await
                .map_err(|error| error.to_string())
        }
        CapabilityKind::ColorTemperature => {
            let endpoint =
                target.endpoints.get(&0x0300).copied().ok_or_else(|| {
                    "the device does not expose a Color Control cluster".to_owned()
                })?;
            let mireds = color_temperature_mireds(&value)?;
            let transition = core::units::Deciseconds::try_from(3_u16)
                .map_err(|_| "invalid transition duration".to_owned())?;
            let destination =
                core::destination::Device::new(target.address.short_id(), endpoint).into();
            coordinator
                .move_to_color_temperature(
                    destination,
                    source,
                    mireds,
                    transition,
                    apis_saltans_zcl::Options::default(),
                )
                .await
                .map_err(|error| error.to_string())
        }
        _ => Err(
            "this Zigbee capability is read-only or does not have a native command codec".into(),
        ),
    }
}

fn color_temperature_mireds(value: &CapabilityValue) -> Result<core::units::Mireds, String> {
    let value = value
        .number()
        .filter(|value| (153.0..=500.0).contains(value))
        .ok_or_else(|| "color temperature must be between 153 and 500 mired".to_owned())?;
    core::units::Mireds::try_from(value.round() as u16)
        .map_err(|_| "invalid color temperature".to_owned())
}

fn zigbee_quirk(manufacturer: Option<&str>, model: Option<&str>) -> Option<ZigbeeQuirk> {
    let manufacturer = manufacturer.unwrap_or_default().to_ascii_lowercase();
    let model = model.unwrap_or_default().to_ascii_lowercase();
    if manufacturer.contains("lumi") || manufacturer.contains("aqara") || model.starts_with("lumi.")
    {
        Some(ZigbeeQuirk::Aqara)
    } else if manufacturer.contains("ikea") || model.starts_with("tradfri") {
        Some(ZigbeeQuirk::Ikea)
    } else if manufacturer.contains("sonoff")
        || manufacturer.contains("ewelink")
        || model.starts_with("snzb-")
    {
        Some(ZigbeeQuirk::Sonoff)
    } else {
        None
    }
}

fn decode_attribute_report_with_quirk(
    cluster: u16,
    attribute: u16,
    data: &apis_saltans_hw::core::types::Type,
    quirk: Option<ZigbeeQuirk>,
) -> Option<ObservedCapability> {
    if cluster == 0x0001 && attribute == 0x0020 && quirk == Some(ZigbeeQuirk::Aqara) {
        let voltage = unsigned_value(data)? / 10.0;
        let percentage = ((voltage - 2.7) / 0.3 * 100.0).clamp(0.0, 100.0);
        return Some(ObservedCapability {
            name: None,
            kind: CapabilityKind::Battery,
            value: CapabilityValue::Number(percentage.round()),
            unit: Some("%".into()),
            writable: false,
            options: vec![],
        });
    }
    decode_attribute_report(cluster, attribute, data)
}

fn decode_attribute_report(
    cluster: u16,
    attribute: u16,
    data: &apis_saltans_hw::core::types::Type,
) -> Option<ObservedCapability> {
    let kind = crate::integrations::zigbee_cluster_capability(cluster, attribute)?;
    let (value, unit, writable) = match kind {
        CapabilityKind::Temperature => (
            CapabilityValue::Number(signed_value(data)? / 100.0),
            Some("°C"),
            false,
        ),
        CapabilityKind::Pressure => (
            CapabilityValue::Number(signed_value(data)?),
            Some("hPa"),
            false,
        ),
        CapabilityKind::Humidity => (
            CapabilityValue::Number(unsigned_value(data)? / 100.0),
            Some("%"),
            false,
        ),
        CapabilityKind::Illuminance => {
            let encoded = unsigned_value(data)?;
            let lux = if encoded <= 0.0 {
                0.0
            } else {
                10_f64.powf((encoded - 1.0) / 10_000.0)
            };
            (CapabilityValue::Number(lux), Some("lx"), false)
        }
        CapabilityKind::Battery => (
            CapabilityValue::Number(unsigned_value(data)? / 2.0),
            Some("%"),
            false,
        ),
        CapabilityKind::Switch => (CapabilityValue::Boolean(boolean_value(data)?), None, true),
        CapabilityKind::Brightness => (
            CapabilityValue::Number((unsigned_value(data)? / 254.0 * 100.0).clamp(0.0, 100.0)),
            Some("%"),
            true,
        ),
        CapabilityKind::ColorTemperature => (
            CapabilityValue::Number(unsigned_value(data)?),
            Some("mired"),
            true,
        ),
        CapabilityKind::Occupancy => (
            CapabilityValue::Boolean(bitmap_value(data)? & 1 != 0),
            None,
            false,
        ),
        CapabilityKind::Contact => (
            CapabilityValue::Boolean(bitmap_value(data)? & 1 != 0),
            None,
            false,
        ),
        CapabilityKind::Energy => (
            CapabilityValue::Number(unsigned_value(data)?),
            Some("kWh"),
            false,
        ),
        CapabilityKind::Voltage => (
            CapabilityValue::Number(unsigned_value(data)? / 10.0),
            Some("V"),
            false,
        ),
        CapabilityKind::Current => (
            CapabilityValue::Number(unsigned_value(data)? / 1_000.0),
            Some("A"),
            false,
        ),
        CapabilityKind::Power => (
            CapabilityValue::Number(signed_value(data).or_else(|| unsigned_value(data))?),
            Some("W"),
            false,
        ),
        _ => return None,
    };
    Some(ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    })
}

fn boolean_value(data: &apis_saltans_hw::core::types::Type) -> Option<bool> {
    use apis_saltans_hw::core::types::Type;

    match data {
        Type::Boolean(value) => bool::try_from(*value).ok(),
        _ => unsigned_value(data).map(|value| value != 0.0),
    }
}

fn bitmap_value(data: &apis_saltans_hw::core::types::Type) -> Option<u64> {
    use apis_saltans_hw::core::types::Type;

    match data {
        Type::Map8(value) => Some(u64::from(*value)),
        Type::Map16(value) => Some(u64::from(value.into_inner())),
        Type::Map32(value) => Some(u64::from(value.into_inner())),
        Type::Map64(value) => Some(*value),
        _ => unsigned_value(data).map(|value| value as u64),
    }
}

fn unsigned_value(data: &apis_saltans_hw::core::types::Type) -> Option<f64> {
    use apis_saltans_hw::core::types::Type;

    match data {
        Type::Uint8(value) => value.as_option().map(f64::from),
        Type::Uint16(value) => value.as_option().map(f64::from),
        Type::Uint24(value) => Option::<u32>::from(*value).map(f64::from),
        Type::Uint32(value) => value.as_option().map(f64::from),
        Type::Uint40(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint48(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint56(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint64(value) => value.as_option().map(|value| value as f64),
        _ => None,
    }
}

fn signed_value(data: &apis_saltans_hw::core::types::Type) -> Option<f64> {
    use apis_saltans_hw::core::types::Type;

    match data {
        Type::Int8(value) => value.as_option().map(f64::from),
        Type::Int16(value) => value.as_option().map(f64::from),
        Type::Int24(value) => Option::<i32>::from(*value).map(f64::from),
        Type::Int32(value) => value.as_option().map(f64::from),
        Type::Int40(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int48(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int56(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int64(value) => value.as_option().map(|value| value as f64),
        _ => None,
    }
}

fn seed_capability_for_cluster(cluster: u16) -> Option<ObservedCapability> {
    let (attribute, value, unit, writable) = match cluster {
        0x0001 => (0x0021, CapabilityValue::Number(0.0), Some("%"), false),
        0x0006 => (0x0000, CapabilityValue::Boolean(false), None, true),
        0x0008 => (0x0000, CapabilityValue::Number(0.0), Some("%"), true),
        0x0300 => (0x0007, CapabilityValue::Number(250.0), Some("mired"), true),
        0x0400 => (0x0000, CapabilityValue::Number(0.0), Some("lx"), false),
        0x0402 => (0x0000, CapabilityValue::Number(0.0), Some("°C"), false),
        0x0403 => (0x0000, CapabilityValue::Number(0.0), Some("hPa"), false),
        0x0405 => (0x0000, CapabilityValue::Number(0.0), Some("%"), false),
        0x0406 => (0x0000, CapabilityValue::Boolean(false), None, false),
        0x0500 => (0x0002, CapabilityValue::Boolean(false), None, false),
        0x0702 => (0x0000, CapabilityValue::Number(0.0), Some("kWh"), false),
        0x0B04 => (0x050B, CapabilityValue::Number(0.0), Some("W"), false),
        _ => return None,
    };
    let kind = crate::integrations::zigbee_cluster_capability(cluster, attribute)?;
    Some(ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    })
}

fn coordinator_endpoints() -> Box<[ezsp::Endpoint]> {
    let descriptor = zdp::SimpleDescriptor::new(
        core::Endpoint::new(1),
        core::Profile::ZigbeeHomeAutomation,
        0x0005,
        zdp::AppFlags::empty(),
        [0x0000_u16, 0x0003, 0x0019].into_iter().collect(),
        [
            0x0000_u16, 0x0001, 0x0003, 0x0006, 0x0008, 0x0019, 0x0300, 0x0400, 0x0402, 0x0403,
            0x0405, 0x0406, 0x0500, 0x0702, 0x0B04,
        ]
        .into_iter()
        .collect(),
    );
    vec![descriptor.into()].into_boxed_slice()
}

fn status_for_config(config: &ZigbeeConfig) -> ZigbeeCommissioningStatus {
    ZigbeeCommissioningStatus {
        enabled: config.enabled,
        state: if config.enabled {
            ZigbeeControllerState::Connecting
        } else {
            ZigbeeControllerState::Disabled
        },
        transport: display_transport(&config.transport),
        channel: config.channel,
        session_id: None,
        permit_join_until: None,
        discovered_devices: 0,
        detail: if config.enabled {
            "Connecting directly to the Zigbee coordinator…".into()
        } else {
            "Native Zigbee is disabled in haven.toml.".into()
        },
    }
}

fn display_transport(transport: &str) -> String {
    transport.to_owned()
}

#[derive(Default)]
struct TaskSet(Vec<JoinHandle<()>>);

impl TaskSet {
    fn spawn(&mut self, future: impl Future<Output = ()> + Send + 'static) {
        self.0.push(tokio::spawn(future));
    }
}

impl Drop for TaskSet {
    fn drop(&mut self) {
        for task in &self.0 {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_joined_clusters_to_typed_capabilities() {
        assert_eq!(
            seed_capability_for_cluster(0x0402).map(|capability| capability.kind),
            Some(crate::domain::CapabilityKind::Temperature)
        );
        assert_eq!(
            seed_capability_for_cluster(0x0006).map(|capability| capability.kind),
            Some(crate::domain::CapabilityKind::Switch)
        );
        assert_eq!(
            seed_capability_for_cluster(0x0300).map(|capability| capability.kind),
            Some(crate::domain::CapabilityKind::ColorTemperature)
        );
        assert!(seed_capability_for_cluster(0xFFFF).is_none());
    }

    #[test]
    fn decodes_standard_zcl_reports_into_platform_values() {
        let temperature = decode_attribute_report(
            0x0402,
            0x0000,
            &core::types::Type::Int16(core::types::Int16::new(2_210)),
        )
        .expect("temperature report");
        assert_eq!(temperature.kind, CapabilityKind::Temperature);
        assert_eq!(temperature.value, CapabilityValue::Number(22.1));

        let humidity = decode_attribute_report(
            0x0405,
            0x0000,
            &core::types::Type::Uint16(core::types::Uint16::new(6_725)),
        )
        .expect("humidity report");
        assert_eq!(humidity.value, CapabilityValue::Number(67.25));

        let battery = decode_attribute_report(
            0x0001,
            0x0021,
            &core::types::Type::Uint8(core::types::Uint8::new(171)),
        )
        .expect("battery report");
        assert_eq!(battery.value, CapabilityValue::Number(85.5));

        let color_temperature = decode_attribute_report(
            0x0300,
            0x0007,
            &core::types::Type::Uint16(core::types::Uint16::new(370)),
        )
        .expect("color temperature report");
        assert_eq!(color_temperature.kind, CapabilityKind::ColorTemperature);
        assert_eq!(color_temperature.value, CapabilityValue::Number(370.0));
        assert_eq!(color_temperature.unit.as_deref(), Some("mired"));
        assert!(color_temperature.writable);
    }

    #[test]
    fn validates_native_color_temperature_commands() {
        assert_eq!(
            color_temperature_mireds(&CapabilityValue::Number(250.0)).map(u16::from),
            Ok(250)
        );
        assert!(color_temperature_mireds(&CapabilityValue::Number(152.0)).is_err());
        assert!(color_temperature_mireds(&CapabilityValue::Boolean(true)).is_err());
    }

    #[test]
    fn builds_standard_configure_reporting_payloads() {
        let temperature = reporting_specs(&BTreeSet::from([0x0402]), None)
            .into_iter()
            .next()
            .expect("temperature reporting spec");
        let frame = configure_reporting_frame(temperature);

        assert_eq!(frame.header().command_id(), CONFIGURE_REPORTING_COMMAND_ID);
        assert!(frame.header().control().disable_default_response());
        assert_eq!(
            frame.payload().as_ref(),
            &[0x00, 0x00, 0x00, 0x29, 30, 0, 88, 2, 10, 0]
        );
    }

    #[test]
    fn only_configures_attributes_for_discovered_clusters() {
        let specs = reporting_specs(&BTreeSet::from([0x0006, 0x0B04, 0xFFFF]), None);

        assert_eq!(specs.len(), 4);
        assert_eq!(
            specs.iter().filter(|spec| spec.cluster == 0x0B04).count(),
            3
        );
        assert!(specs.iter().all(|spec| spec.cluster != 0xFFFF));
    }

    #[test]
    fn selects_bounded_manufacturer_quirks() {
        assert_eq!(
            zigbee_quirk(Some("LUMI"), Some("lumi.weather")),
            Some(ZigbeeQuirk::Aqara)
        );
        assert_eq!(
            zigbee_quirk(Some("IKEA of Sweden"), Some("TRADFRI bulb E27")),
            Some(ZigbeeQuirk::Ikea)
        );
        assert_eq!(
            zigbee_quirk(Some("eWeLink"), Some("SNZB-02D")),
            Some(ZigbeeQuirk::Sonoff)
        );
        assert_eq!(zigbee_quirk(Some("Unknown"), Some("Sensor")), None);
    }

    #[test]
    fn normalises_aqara_battery_voltage_to_percentage() {
        let battery = decode_attribute_report_with_quirk(
            0x0001,
            0x0020,
            &core::types::Type::Uint8(core::types::Uint8::new(29)),
            Some(ZigbeeQuirk::Aqara),
        )
        .expect("Aqara battery voltage");
        assert_eq!(battery.kind, CapabilityKind::Battery);
        assert_eq!(battery.value, CapabilityValue::Number(67.0));
        assert!(
            decode_attribute_report_with_quirk(
                0x0001,
                0x0020,
                &core::types::Type::Uint8(core::types::Uint8::new(29)),
                None,
            )
            .is_none()
        );
    }

    #[test]
    fn applies_sonoff_reporting_thresholds_without_affecting_standard_devices() {
        let clusters = BTreeSet::from([0x0402, 0x0405]);
        let standard = reporting_specs(&clusters, None);
        let sonoff = reporting_specs(&clusters, Some(ZigbeeQuirk::Sonoff));
        assert_eq!(standard[0].minimum_interval, 30);
        assert_eq!(sonoff[0].minimum_interval, 10);
        assert_eq!(sonoff[0].reportable_change, &[5, 0]);
        assert_eq!(sonoff[1].reportable_change, &[50, 0]);
    }

    #[tokio::test]
    async fn rejects_commissioning_without_a_ready_controller() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(120).await,
            Err(StartCommissioningError::ControllerUnavailable)
        ));
    }

    #[tokio::test]
    async fn integration_health_tracks_the_live_controller() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert_eq!(service.integration_status().await, "disabled");
        service.mark_ready().await;
        assert_eq!(service.integration_status().await, "connected");
        service.mark_error("radio disconnected").await;
        assert_eq!(service.integration_status().await, "error");
        assert_eq!(
            service.diagnostics().await.last_error.as_deref(),
            Some("radio disconnected")
        );
    }

    #[tokio::test]
    async fn diagnostics_count_reports_commands_and_reconnects() {
        let (realtime, _) = broadcast::channel(4);
        let config = ZigbeeConfig {
            enabled: true,
            ..ZigbeeConfig::default()
        };
        let service = ZigbeeService::new(&config, realtime);
        service.configure(&config).await;
        service.mark_ready().await;
        service.record_report().await;
        service.record_command(&Ok(())).await;
        service.record_command(&Err("offline".into())).await;

        let diagnostics = service.diagnostics().await;
        assert_eq!(diagnostics.controller_state, ZigbeeControllerState::Ready);
        assert_eq!(diagnostics.reconnect_attempts, 1);
        assert_eq!(diagnostics.reports_received, 1);
        assert_eq!(diagnostics.commands_succeeded, 1);
        assert_eq!(diagnostics.commands_failed, 1);
        assert!(diagnostics.connected_since.is_some());
        assert!(diagnostics.last_report_at.is_some());
    }

    #[tokio::test]
    async fn network_formation_is_explicit_and_consumed_once() {
        let (realtime, _) = broadcast::channel(4);
        let backup_path =
            std::env::temp_dir().join(format!("haven-zigbee-network-{}.json", Uuid::new_v4()));
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                network_backup: backup_path.to_string_lossy().into_owned(),
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        service.mark_error("no network").await;
        assert!(matches!(
            service.create_network("yes").await,
            Err(CreateNetworkError::ConfirmationRequired)
        ));
        assert!(service.take_network_startup().await.is_none());

        let status = service
            .create_network(FORM_NETWORK_CONFIRMATION)
            .await
            .expect("explicit formation request");
        assert_eq!(status.state, ZigbeeControllerState::Connecting);
        assert!(matches!(
            service.take_network_startup().await,
            Some(NetworkStartup::Create(_))
        ));
        assert!(service.take_network_startup().await.is_none());
        assert!(service.backup_status().await.available);
        std::fs::remove_file(backup_path).expect("remove test backup");
    }

    #[test]
    fn network_backups_reject_tampered_credentials() {
        let backup = new_network_backup(15);
        assert!(validate_network_backup(&backup).is_ok());
        assert!(network_credentials(&backup).is_ok());

        let mut tampered = backup;
        let replacement = if tampered.network_key.starts_with("00") {
            "ff"
        } else {
            "00"
        };
        tampered.network_key.replace_range(..2, replacement);
        assert_eq!(
            validate_network_backup(&tampered),
            Err("checksum does not match the network credentials".into())
        );
    }

    #[tokio::test]
    async fn validates_zigbee_ota_headers_before_offering_images() {
        let image_path = std::env::temp_dir().join(format!("haven-ota-{}.ota", Uuid::new_v4()));
        let mut bytes = Vec::with_capacity(56);
        bytes.extend_from_slice(&0x0bee_f11e_u32.to_le_bytes());
        bytes.extend_from_slice(&0x0100_u16.to_le_bytes());
        bytes.extend_from_slice(&56_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0x1234_u16.to_le_bytes());
        bytes.extend_from_slice(&0x0001_u16.to_le_bytes());
        bytes.extend_from_slice(&0x0102_0304_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        let mut description = [0_u8; 32];
        description[..10].copy_from_slice(b"Haven test");
        bytes.extend_from_slice(&description);
        bytes.extend_from_slice(&56_u32.to_le_bytes());
        assert_eq!(bytes.len(), 56);

        persist_ota_image(image_path.clone(), bytes)
            .await
            .expect("write test OTA image");
        let (image, status) = parse_ota_image(image_path.clone())
            .await
            .expect("parse valid OTA image");
        assert_eq!(status.state, ZigbeeOtaState::Offered);
        assert_eq!(status.description.as_deref(), Some("Haven test"));
        assert_eq!(status.manufacturer_code, Some(0x1234));
        assert_eq!(status.file_version, Some(0x0102_0304));
        drop(image);
        std::fs::remove_file(image_path).expect("remove test OTA image");
    }

    #[test]
    fn rejects_oversized_and_truncated_ota_uploads() {
        assert!(validate_ota_size(55).is_err());
        assert!(validate_ota_size(MAX_OTA_IMAGE_BYTES + 1).is_err());
        assert!(validate_ota_size(56).is_ok());
    }

    #[tokio::test]
    async fn restore_requires_confirmation_before_reinitializing_radio() {
        let (realtime, _) = broadcast::channel(4);
        let backup_path =
            std::env::temp_dir().join(format!("haven-zigbee-restore-{}.json", Uuid::new_v4()));
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                network_backup: backup_path.to_string_lossy().into_owned(),
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        service.mark_error("radio requires restore").await;
        let backup = new_network_backup(20);

        assert!(matches!(
            service
                .restore_network(RestoreZigbeeNetworkInput {
                    confirmation: "restore".into(),
                    backup: backup.clone(),
                })
                .await,
            Err(RestoreNetworkError::ConfirmationRequired)
        ));
        service
            .restore_network(RestoreZigbeeNetworkInput {
                confirmation: RESTORE_NETWORK_CONFIRMATION.into(),
                backup,
            })
            .await
            .expect("confirmed restore");
        assert!(matches!(
            service.take_network_startup().await,
            Some(NetworkStartup::Restore(_))
        ));
        std::fs::remove_file(backup_path).expect("remove test backup");
    }

    #[tokio::test]
    async fn healthy_or_disabled_radios_cannot_be_reformed() {
        let (realtime, _) = broadcast::channel(4);
        let disabled = ZigbeeService::new(&ZigbeeConfig::default(), realtime.clone());
        assert!(matches!(
            disabled.create_network(FORM_NETWORK_CONFIRMATION).await,
            Err(CreateNetworkError::Disabled)
        ));

        let healthy = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        healthy.mark_ready().await;
        assert!(matches!(
            healthy.create_network(FORM_NETWORK_CONFIRMATION).await,
            Err(CreateNetworkError::ControllerNotFailed)
        ));
    }

    #[tokio::test]
    async fn validates_commissioning_window_before_contacting_radio() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(255).await,
            Err(StartCommissioningError::InvalidDuration)
        ));
    }

    #[tokio::test]
    async fn commissioning_uses_the_coordinator_command_boundary() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        let (commands, mut receiver) = mpsc::channel(1);
        service.set_commands(Some(commands)).await;
        tokio::spawn(async move {
            let Some(Command::PermitJoin { seconds, response }) = receiver.recv().await else {
                return;
            };
            assert_eq!(seconds, 120);
            let _ = response.send(Ok(Utc::now() + chrono::Duration::seconds(120)));
        });

        let status = service
            .start_commissioning(120)
            .await
            .expect("pairing opens");
        assert_eq!(status.state, ZigbeeControllerState::Commissioning);
        assert!(status.session_id.is_some());
        assert!(status.permit_join_until.is_some());
    }

    #[tokio::test]
    async fn capability_commands_use_the_coordinator_boundary() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        let (commands, mut receiver) = mpsc::channel(1);
        service.set_commands(Some(commands)).await;
        tokio::spawn(async move {
            let Some(Command::SetCapability {
                address,
                kind,
                value,
                response,
            }) = receiver.recv().await
            else {
                return;
            };
            assert_eq!(address, "zigbee:00:11:22:33:44:55:66:77");
            assert_eq!(kind, CapabilityKind::Switch);
            assert_eq!(value, CapabilityValue::Boolean(true));
            let _ = response.send(Ok(()));
        });

        service
            .command(
                "zigbee:00:11:22:33:44:55:66:77".into(),
                CapabilityKind::Switch,
                CapabilityValue::Boolean(true),
            )
            .await
            .expect("command reaches coordinator boundary");
    }
}
