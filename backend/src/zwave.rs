use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use arc_swap::ArcSwap;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{ChildStdin, Command},
    sync::{Mutex, RwLock, mpsc, oneshot},
    time::timeout,
};
use uuid::Uuid;

use crate::{
    config::{Config, ZWaveConfig},
    domain::{
        CapabilityKind, CapabilityValue, RestoreZWaveNetworkInput, ZWaveBackupStatus,
        ZWaveControllerState, ZWaveControllerStatus, ZWaveNetworkBackup, ZWaveNodeSummary,
        ZWaveOperationInput,
    },
    integrations::ObservedCapability,
};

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
    observations: mpsc::UnboundedSender<ZWaveObservationBatch>,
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
        observations: mpsc::UnboundedSender<ZWaveObservationBatch>,
    ) -> Self {
        Self {
            status: Arc::new(RwLock::new(status_for_config(config))),
            writer: Arc::new(Mutex::new(None)),
            pending: Arc::new(Mutex::new(HashMap::new())),
            targets: Arc::new(RwLock::new(HashMap::new())),
            observations,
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

pub async fn supervise(service: ZWaveService, config: Arc<ArcSwap<Config>>) {
    let mut reconnect_delay = Duration::from_secs(1);
    loop {
        let current = config.load().zwave.clone();
        *service.active_config.write().await = current.clone();
        if !current.enabled {
            service.set_disabled(&current).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            reconnect_delay = Duration::from_secs(1);
            continue;
        }
        match run_driver(service.clone(), current.clone(), config.clone()).await {
            Ok(DriverExit::ConfigChanged) => reconnect_delay = Duration::from_secs(1),
            Ok(DriverExit::Stopped) => {
                service
                    .set_error("The Z-Wave driver stopped unexpectedly.")
                    .await;
                tokio::time::sleep(reconnect_delay).await;
                reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
            }
            Err(error) => {
                tracing::warn!(%error, "Z-Wave controller unavailable");
                service.set_error(&error.to_string()).await;
                tokio::time::sleep(reconnect_delay).await;
                reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
            }
        }
    }
}

enum DriverExit {
    ConfigChanged,
    Stopped,
}

async fn run_driver(
    service: ZWaveService,
    active: ZWaveConfig,
    config: Arc<ArcSwap<Config>>,
) -> Result<DriverExit, ZWaveError> {
    tokio::fs::create_dir_all(&active.cache_dir)
        .await
        .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    if let Some(parent) = Path::new(&active.network_backup).parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    }
    {
        let mut status = service.status.write().await;
        *status = status_for_config(&active);
        status.state = ZWaveControllerState::Starting;
        status.detail = format!("Opening {} securely…", active.serial_port);
    }
    service.targets.write().await.clear();
    let mut child = Command::new(&active.node_command)
        .arg(&active.driver_script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stdin is unavailable".into()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stdout is unavailable".into()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stderr is unavailable".into()))?;
    *service.writer.lock().await = Some(stdin);
    let reader_service = service.clone();
    let reader = tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            match serde_json::from_str::<Value>(&line) {
                Ok(message) => process_message(&reader_service, message).await,
                Err(error) => tracing::warn!(%error, "invalid Z-Wave driver message"),
            }
        }
    });
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            tracing::debug!(message = %line, "Z-Wave driver");
        }
    });

    let configure = json!({
        "op":"configure",
        "serial_port":active.serial_port,
        "cache_dir":active.cache_dir,
        "s2_access_control_key":active.s2_access_control_key,
        "s2_authenticated_key":active.s2_authenticated_key,
        "s2_unauthenticated_key":active.s2_unauthenticated_key,
        "s0_legacy_key":active.s0_legacy_key,
        "s2_lr_access_control_key":active.s2_lr_access_control_key,
        "s2_lr_authenticated_key":active.s2_lr_authenticated_key,
    });
    service.request(configure).await?;
    loop {
        tokio::select! {
            result = child.wait() => {
                reader.abort();
                *service.writer.lock().await = None;
                fail_pending(&service, "Z-Wave driver stopped").await;
                result.map_err(|error| ZWaveError::Driver(error.to_string()))?;
                return Ok(DriverExit::Stopped);
            }
            _ = tokio::time::sleep(Duration::from_secs(2)) => {
                if config.load().zwave != active || service.generation.swap(0, Ordering::SeqCst) > 0 {
                    let _ = child.kill().await;
                    reader.abort();
                    *service.writer.lock().await = None;
                    fail_pending(&service, "Z-Wave driver restarted").await;
                    return Ok(DriverExit::ConfigChanged);
                }
            }
        }
    }
}

impl ZWaveService {
    async fn set_disabled(&self, config: &ZWaveConfig) {
        *self.status.write().await = status_for_config(config);
        *self.writer.lock().await = None;
        self.targets.write().await.clear();
    }

    async fn set_error(&self, detail: &str) {
        let mut status = self.status.write().await;
        status.state = ZWaveControllerState::Error;
        status.detail = detail.to_owned();
    }
}

async fn fail_pending(service: &ZWaveService, reason: &str) {
    for (_, sender) in service.pending.lock().await.drain() {
        let _ = sender.send(Err(reason.to_owned()));
    }
}

async fn process_message(service: &ZWaveService, message: Value) {
    match message.get("type").and_then(Value::as_str) {
        Some("response") => {
            if let Some(id) = message
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| Uuid::parse_str(id).ok())
                && let Some(sender) = service.pending.lock().await.remove(&id)
            {
                let result = if message.get("ok").and_then(Value::as_bool) == Some(true) {
                    Ok(message.get("result").cloned().unwrap_or(Value::Null))
                } else {
                    Err(message
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown Z-Wave driver error")
                        .to_owned())
                };
                let _ = sender.send(result);
            }
        }
        Some("ready") => {
            if let Ok(ready) = serde_json::from_value::<RawReady>(message) {
                let nodes = ready.nodes.iter().map(node_summary).collect::<Vec<_>>();
                let backup_path = PathBuf::from(&service.active_config.read().await.network_backup);
                {
                    let mut status = service.status.write().await;
                    status.state = ZWaveControllerState::Ready;
                    status.driver_version = ready.driver_version;
                    status.home_id = ready.home_id.map(|id| format!("{id:08X}"));
                    status.controller_node_id = ready.controller_node_id;
                    status.nodes = nodes;
                    status.backup_available = backup_path.exists();
                    status.detail =
                        format!("Connected locally with {} node(s).", status.nodes.len());
                }
                for node in ready.nodes {
                    process_node(service, node).await;
                }
            }
        }
        Some("node") | Some("node_added") => {
            if let Some(node) = message.get("node").cloned()
                && let Ok(node) = serde_json::from_value::<RawNode>(node)
            {
                upsert_node_status(service, &node).await;
                process_node(service, node).await;
            }
        }
        Some("value") => {
            if let Ok(update) = serde_json::from_value::<RawValueUpdate>(message) {
                upsert_node_status(service, &update.node).await;
                process_value(service, &update.node, update.value).await;
            }
        }
        Some("availability") => {
            if let (Some(node_id), Some(status)) = (
                message.get("node_id").and_then(Value::as_u64),
                message.get("status").and_then(Value::as_i64),
            ) {
                let available = status != 3;
                let _ = service.observations.send(ZWaveObservationBatch {
                    address: format!("node-{node_id}-endpoint-0"),
                    name: format!("Z-Wave device {node_id}"),
                    manufacturer: None,
                    model: None,
                    observations: vec![ObservedCapability {
                        name: None,
                        kind: CapabilityKind::Connectivity,
                        value: CapabilityValue::Boolean(available),
                        unit: None,
                        writable: false,
                        options: Vec::new(),
                    }],
                });
            }
        }
        Some("node_removed") => {
            if let Some(node_id) = message.get("node_id").and_then(Value::as_u64) {
                service
                    .status
                    .write()
                    .await
                    .nodes
                    .retain(|node| u64::from(node.node_id) != node_id);
                service
                    .targets
                    .write()
                    .await
                    .retain(|_, target| u64::from(target.node_id) != node_id);
            }
        }
        Some("operation") => {
            let operation = message
                .get("operation")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let state = message
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut status = service.status.write().await;
            if state == "started" {
                status.state = if operation == "inclusion" {
                    ZWaveControllerState::Including
                } else {
                    ZWaveControllerState::Excluding
                };
                status.detail =
                    format!("Z-Wave {operation} is active. Put the device into pairing mode.");
            } else {
                status.state = ZWaveControllerState::Ready;
                status.detail = if state == "failed" {
                    format!("Z-Wave {operation} failed. Check the device distance and reset state.")
                } else {
                    format!("Z-Wave {operation} stopped.")
                };
            }
        }
        Some("error") => {
            let detail = message
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("Z-Wave driver error");
            service.set_error(detail).await;
        }
        _ => {}
    }
}

async fn process_node(service: &ZWaveService, node: RawNode) {
    for value in node.values.clone() {
        process_value(service, &node, value).await;
    }
}

async fn process_value(service: &ZWaveService, node: &RawNode, raw: RawValue) {
    let Some(observation) = map_value(&raw) else {
        return;
    };
    let endpoint = raw.value_id.endpoint.unwrap_or(0);
    let address = format!("node-{}-endpoint-{endpoint}", node.node_id);
    if observation.writable {
        service.targets.write().await.insert(
            target_key(&address, &observation.kind),
            ZWaveTarget {
                node_id: node.node_id,
                value_id: raw.value_id.clone(),
            },
        );
    }
    let endpoint_suffix = (endpoint > 0).then(|| format!(" · Endpoint {endpoint}"));
    let _ = service.observations.send(ZWaveObservationBatch {
        address,
        name: format!("{}{}", node.name, endpoint_suffix.unwrap_or_default()),
        manufacturer: node.manufacturer.clone(),
        model: node.model.clone(),
        observations: vec![observation],
    });
}

async fn upsert_node_status(service: &ZWaveService, node: &RawNode) {
    let summary = node_summary(node);
    let mut status = service.status.write().await;
    if let Some(current) = status
        .nodes
        .iter_mut()
        .find(|current| current.node_id == node.node_id)
    {
        *current = summary;
    } else {
        status.nodes.push(summary);
        status.nodes.sort_by_key(|node| node.node_id);
    }
}

fn node_summary(node: &RawNode) -> ZWaveNodeSummary {
    ZWaveNodeSummary {
        node_id: node.node_id,
        name: node.name.clone(),
        manufacturer: node.manufacturer.clone(),
        model: node.model.clone(),
        firmware_version: node.firmware_version.clone(),
        ready: node.ready,
        secure: node.highest_security_class.is_some_and(|class| class >= 0),
    }
}

fn map_value(raw: &RawValue) -> Option<ObservedCapability> {
    if raw.metadata.secret || raw.value.is_null() {
        return None;
    }
    let description = normalized_description(raw);
    if [
        "user code",
        "credential",
        "network key",
        "device specific key",
        "dsk",
    ]
    .iter()
    .any(|sensitive| description.contains(sensitive))
    {
        return None;
    }
    let kind = classify_value(&description, raw)?;
    let value = normalize_value(&kind, &raw.value, &raw.metadata.states)?;
    let options = raw
        .metadata
        .states
        .as_ref()
        .map(|states| states.values().cloned().collect())
        .unwrap_or_default();
    Some(ObservedCapability {
        name: None,
        kind,
        value,
        unit: raw.metadata.unit.clone(),
        writable: raw.metadata.writable,
        options,
    })
}

fn classify_value(description: &str, raw: &RawValue) -> Option<CapabilityKind> {
    let unit = raw
        .metadata
        .unit
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let event = raw.event || !raw.metadata.stateful;
    let contains = |needles: &[&str]| needles.iter().any(|needle| description.contains(needle));
    if event
        || contains(&[
            "central scene",
            "scene event",
            "keypad button",
            "button press",
        ])
    {
        return Some(CapabilityKind::ButtonEvent);
    }
    if contains(&[
        "target temperature",
        "heating setpoint",
        "cooling setpoint",
        "thermostat setpoint",
    ]) {
        return Some(CapabilityKind::TargetTemperature);
    }
    if contains(&["temperature", "air temperature", "water temperature"])
        || matches!(unit.as_str(), "°c" | "°f" | "c" | "f")
    {
        return Some(CapabilityKind::Temperature);
    }
    if contains(&["relative humidity", "humidity"]) {
        return Some(CapabilityKind::Humidity);
    }
    if contains(&["illuminance", "luminance", "lux"]) || unit == "lx" {
        return Some(CapabilityKind::Illuminance);
    }
    if contains(&["carbon dioxide", "co2"]) {
        return Some(CapabilityKind::CarbonDioxide);
    }
    if contains(&["carbon monoxide", "co alarm"]) {
        return Some(CapabilityKind::CarbonMonoxide);
    }
    if contains(&["volatile organic", "voc"]) {
        return Some(CapabilityKind::VolatileOrganicCompounds);
    }
    if contains(&["pm2.5", "pm 2.5"]) {
        return Some(CapabilityKind::Pm25);
    }
    if contains(&["air quality", "aqi"]) {
        return Some(CapabilityKind::AirQuality);
    }
    if contains(&["water leak", "leak detected", "water alarm"]) {
        return Some(CapabilityKind::MoistureDetected);
    }
    if contains(&["smoke", "fire alarm"]) {
        return Some(CapabilityKind::Smoke);
    }
    if contains(&["motion", "home security motion"]) {
        return Some(CapabilityKind::Motion);
    }
    if contains(&["occupancy", "presence"]) {
        return Some(CapabilityKind::Occupancy);
    }
    if contains(&["contact", "door open", "window open", "access control door"]) {
        return Some(CapabilityKind::Contact);
    }
    if contains(&["tamper"]) {
        return Some(CapabilityKind::Tamper);
    }
    if contains(&["battery low", "low battery"]) {
        return Some(CapabilityKind::BatteryLow);
    }
    if contains(&["battery level", "battery"]) && (unit == "%" || raw.value.is_number()) {
        return Some(CapabilityKind::Battery);
    }
    if contains(&["door lock", "locked", "lock state"]) {
        return Some(CapabilityKind::Lock);
    }
    if contains(&[
        "cover",
        "blind",
        "shade",
        "barrier",
        "window covering",
        "position",
    ]) && unit == "%"
    {
        return Some(CapabilityKind::CoverPosition);
    }
    if contains(&["fan mode", "fan state"]) {
        return Some(CapabilityKind::Fan);
    }
    if contains(&["fan speed", "fan level"]) {
        return Some(CapabilityKind::FanPercentage);
    }
    if contains(&["thermostat mode", "hvac mode"]) {
        return Some(CapabilityKind::HvacMode);
    }
    if contains(&["active power", "power consumption", "electric power"]) || unit == "w" {
        return Some(CapabilityKind::Power);
    }
    if contains(&["energy consumption", "electric energy"]) || matches!(unit.as_str(), "kwh" | "wh")
    {
        return Some(CapabilityKind::Energy);
    }
    if contains(&["voltage"]) || unit == "v" {
        return Some(CapabilityKind::Voltage);
    }
    if contains(&["electric current", "current measurement"]) || unit == "a" {
        return Some(CapabilityKind::Current);
    }
    if contains(&["frequency"]) || unit == "hz" {
        return Some(CapabilityKind::Frequency);
    }
    if contains(&["multilevel switch", "dimmer", "brightness", "current value"]) && unit == "%" {
        return Some(CapabilityKind::Brightness);
    }
    if contains(&[
        "binary switch",
        "switch state",
        "target value",
        "current value",
    ]) && (raw.value.is_boolean() || raw.value.is_number())
    {
        return Some(CapabilityKind::Switch);
    }
    match raw.metadata.value_type.as_str() {
        "boolean" => Some(CapabilityKind::GenericBoolean),
        "number" => Some(CapabilityKind::Count),
        "string" => Some(CapabilityKind::Text),
        _ => None,
    }
}

fn normalize_value(
    kind: &CapabilityKind,
    raw: &Value,
    states: &Option<HashMap<String, String>>,
) -> Option<CapabilityValue> {
    let boolean_kind = matches!(
        kind,
        CapabilityKind::Switch
            | CapabilityKind::Lock
            | CapabilityKind::Contact
            | CapabilityKind::Motion
            | CapabilityKind::Occupancy
            | CapabilityKind::Smoke
            | CapabilityKind::MoistureDetected
            | CapabilityKind::Tamper
            | CapabilityKind::BatteryLow
            | CapabilityKind::GenericBoolean
    );
    if boolean_kind {
        return raw
            .as_bool()
            .map(CapabilityValue::Boolean)
            .or_else(|| {
                raw.as_f64()
                    .map(|value| CapabilityValue::Boolean(value != 0.0))
            })
            .or_else(|| {
                raw.as_str().map(|value| {
                    CapabilityValue::Boolean(matches!(
                        value.to_ascii_lowercase().as_str(),
                        "on" | "true" | "locked" | "open" | "active" | "detected"
                    ))
                })
            });
    }
    if let Some(number) = raw.as_f64().filter(|number| number.is_finite()) {
        if matches!(
            kind,
            CapabilityKind::HvacMode
                | CapabilityKind::Fan
                | CapabilityKind::Text
                | CapabilityKind::ButtonEvent
        ) {
            let key = if number.fract() == 0.0 {
                format!("{}", number as i64)
            } else {
                number.to_string()
            };
            if let Some(label) = states.as_ref().and_then(|states| states.get(&key)) {
                return Some(CapabilityValue::Text(label.clone()));
            }
        }
        return Some(CapabilityValue::Number(number));
    }
    if let Some(value) = raw.as_str() {
        return Some(CapabilityValue::Text(value.to_owned()));
    }
    if let Some(values) = raw
        .as_array()
        .filter(|values| values.iter().all(Value::is_string))
    {
        return Some(CapabilityValue::TextList(
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        ));
    }
    serde_json::to_string(raw).ok().map(CapabilityValue::Text)
}

fn normalized_description(raw: &RawValue) -> String {
    [
        raw.value_id.command_class_name.as_deref(),
        raw.value_id.property_name.as_deref(),
        raw.value_id.property_key_name.as_deref(),
        raw.metadata.label.as_deref(),
        raw.metadata.description.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .to_ascii_lowercase()
}

fn capability_value_to_json(value: CapabilityValue) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

fn target_key(address: &str, kind: &CapabilityKind) -> String {
    format!(
        "{address}:{}",
        serde_json::to_string(kind).unwrap_or_default()
    )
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

#[derive(Debug, Clone, Deserialize)]
struct RawValue {
    value_id: RawValueId,
    value: Value,
    metadata: RawMetadata,
    #[serde(default)]
    event: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawValueId {
    command_class: u16,
    command_class_name: Option<String>,
    endpoint: Option<u16>,
    property: Value,
    property_name: Option<String>,
    property_key: Option<Value>,
    property_key_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawMetadata {
    #[serde(rename = "type")]
    value_type: String,
    writable: bool,
    label: Option<String>,
    description: Option<String>,
    unit: Option<String>,
    states: Option<HashMap<String, String>>,
    #[serde(default = "default_true")]
    stateful: bool,
    #[serde(default)]
    secret: bool,
}

const fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(description: &str, value: Value, unit: Option<&str>, writable: bool) -> RawValue {
        RawValue {
            value_id: RawValueId {
                command_class: 49,
                command_class_name: Some(description.into()),
                endpoint: Some(0),
                property: json!("value"),
                property_name: None,
                property_key: None,
                property_key_name: None,
            },
            value,
            metadata: RawMetadata {
                value_type: "number".into(),
                writable,
                label: None,
                description: None,
                unit: unit.map(str::to_owned),
                states: None,
                stateful: true,
                secret: false,
            },
            event: false,
        }
    }

    #[test]
    fn maps_common_sensor_and_actuator_values() {
        let temperature = map_value(&raw(
            "Multilevel Sensor Air temperature",
            json!(22.4),
            Some("°C"),
            false,
        ))
        .expect("temperature");
        assert_eq!(temperature.kind, CapabilityKind::Temperature);
        assert_eq!(temperature.value, CapabilityValue::Number(22.4));
        let switch = map_value(&raw("Binary Switch current value", json!(true), None, true))
            .expect("switch");
        assert_eq!(switch.kind, CapabilityKind::Switch);
        assert_eq!(switch.value, CapabilityValue::Boolean(true));
        assert!(switch.writable);
    }

    #[test]
    fn maps_safety_and_energy_values() {
        assert_eq!(
            map_value(&raw(
                "Notification Water leak detected",
                json!(1),
                None,
                false
            ))
            .expect("leak")
            .kind,
            CapabilityKind::MoistureDetected
        );
        assert_eq!(
            map_value(&raw(
                "Meter Electric energy",
                json!(4.2),
                Some("kWh"),
                false
            ))
            .expect("energy")
            .kind,
            CapabilityKind::Energy
        );
        assert_eq!(
            map_value(&raw("Meter Active power", json!(52.0), Some("W"), false))
                .expect("power")
                .kind,
            CapabilityKind::Power
        );
    }

    #[test]
    fn never_exposes_credentials_as_capabilities() {
        assert!(map_value(&raw("User Code credential", json!("1234"), None, true)).is_none());
        let mut secret = raw("Configuration", json!(1), None, true);
        secret.metadata.secret = true;
        assert!(map_value(&secret).is_none());
    }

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
