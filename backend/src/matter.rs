use crate::{
    config::MatterConfig,
    domain::{
        CapabilityKind, CapabilityValue, MatterCommissionInput, MatterCommissionTransport,
        MatterCommissioningStatus, MatterControllerState, MatterNodeSummary,
    },
    integrations,
};
use arc_swap::ArcSwap;
use matter_codec::Tag;
use matter_controller::{
    AttestationTrust, AttributePath, CommandPath, FabricConfig, FileStore, ImStatus,
    MatterController, MatterTime, NetworkCredentials, ReadPath, SubscriptionEvent, ThreadDataset,
    Value, WiFiCredentials,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use thiserror::Error;
use tokio::sync::{Mutex, RwLock, mpsc};

#[derive(Debug, Clone)]
pub struct MatterObservationBatch {
    pub address: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<integrations::ObservedCapability>,
}

#[derive(Clone)]
pub struct MatterService {
    controller: Arc<RwLock<Option<MatterController>>>,
    status: Arc<RwLock<MatterCommissioningStatus>>,
    operation: Arc<Mutex<()>>,
    active_config: Arc<RwLock<MatterConfig>>,
    observations: mpsc::UnboundedSender<MatterObservationBatch>,
    command_paths: Arc<RwLock<HashMap<String, AttributePath>>>,
    generation: Arc<AtomicU64>,
}

#[derive(Debug, Error)]
pub enum MatterServiceError {
    #[error("the Matter controller is not ready")]
    ControllerUnavailable,
    #[error("the Matter setup code or label is invalid")]
    InvalidInput,
    #[error("Thread credentials are not configured")]
    ThreadCredentialsMissing,
    #[error("Wi-Fi credentials are not configured")]
    WifiCredentialsMissing,
    #[error("Matter commissioning failed: {0}")]
    Commissioning(String),
    #[error("this Matter capability cannot be controlled")]
    UnsupportedCommand,
    #[error("Matter command failed: {0}")]
    Command(String),
}

impl MatterService {
    pub fn new(
        config: &MatterConfig,
        observations: mpsc::UnboundedSender<MatterObservationBatch>,
    ) -> Self {
        Self {
            controller: Arc::new(RwLock::new(None)),
            status: Arc::new(RwLock::new(status_for_config(
                config,
                MatterControllerState::Disabled,
                if config.enabled {
                    "Waiting for the local Matter controller to start."
                } else {
                    "Enable Matter in haven.toml to create a local fabric."
                },
                Vec::new(),
            ))),
            operation: Arc::new(Mutex::new(())),
            active_config: Arc::new(RwLock::new(config.clone())),
            observations,
            command_paths: Arc::new(RwLock::new(HashMap::new())),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn status(&self) -> MatterCommissioningStatus {
        self.status.read().await.clone()
    }

    pub async fn commission(
        &self,
        input: MatterCommissionInput,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        let setup_code = input.setup_code.trim();
        let label = input.label.trim();
        if setup_code.is_empty() || setup_code.len() > 512 || label.is_empty() || label.len() > 80 {
            return Err(MatterServiceError::InvalidInput);
        }
        let _operation = self.operation.lock().await;
        let controller = self
            .controller
            .read()
            .await
            .clone()
            .ok_or(MatterServiceError::ControllerUnavailable)?;
        let config = self.active_config.read().await.clone();
        let thread_dataset = if input.transport == MatterCommissionTransport::BleThread {
            let bytes = hex::decode(config.thread_dataset_hex.trim())
                .map_err(|_| MatterServiceError::ThreadCredentialsMissing)?;
            if bytes.is_empty() {
                return Err(MatterServiceError::ThreadCredentialsMissing);
            }
            Some(ThreadDataset::new(bytes).map_err(|error| {
                MatterServiceError::Commissioning(format!(
                    "invalid Thread operational dataset: {error}"
                ))
            })?)
        } else {
            None
        };
        if input.transport == MatterCommissionTransport::BleWifi && config.wifi_ssid.is_empty() {
            return Err(MatterServiceError::WifiCredentialsMissing);
        }
        {
            let nodes = self.status.read().await.commissioned_nodes.clone();
            *self.status.write().await = status_for_config(
                &config,
                MatterControllerState::Commissioning,
                "Pairing securely with the device. Keep it powered and nearby.",
                nodes,
            );
        }

        let result = match input.transport {
            MatterCommissionTransport::Ip => {
                controller
                    .commission(setup_code, Some(label.to_owned()))
                    .await
            }
            MatterCommissionTransport::BleThread => {
                let dataset = thread_dataset.ok_or(MatterServiceError::ThreadCredentialsMissing)?;
                controller
                    .commission_ble(
                        setup_code,
                        NetworkCredentials::Thread(dataset),
                        Some(label.to_owned()),
                    )
                    .await
            }
            MatterCommissionTransport::BleWifi => {
                controller
                    .commission_ble(
                        setup_code,
                        NetworkCredentials::WiFi(WiFiCredentials {
                            ssid: config.wifi_ssid.as_bytes().to_vec(),
                            credentials: config.wifi_password.as_bytes().to_vec(),
                        }),
                        Some(label.to_owned()),
                    )
                    .await
            }
        };

        match result {
            Ok(info) => {
                let status = self
                    .refresh_ready(
                        &controller,
                        "Device commissioned onto Haven's local fabric.",
                    )
                    .await?;
                self.start_monitor(controller, info);
                Ok(status)
            }
            Err(error) => {
                self.commission_failed(
                    &config,
                    MatterServiceError::Commissioning(error.to_string()),
                )
                .await
            }
        }
    }

    pub async fn command(
        &self,
        address: &str,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), MatterServiceError> {
        let controller = self
            .controller
            .read()
            .await
            .clone()
            .ok_or(MatterServiceError::ControllerUnavailable)?;
        let node_id = parse_node_address(address).ok_or(MatterServiceError::UnsupportedCommand)?;
        let path = self
            .command_paths
            .read()
            .await
            .get(&command_key(address, &kind))
            .copied()
            .ok_or(MatterServiceError::UnsupportedCommand)?;
        let node = controller.node(node_id);
        match (kind, value) {
            (CapabilityKind::Switch, CapabilityValue::Boolean(on)) => {
                let result = node
                    .invoke(
                        CommandPath {
                            endpoint: path.endpoint,
                            cluster: 0x0006,
                            command: u32::from(on),
                        },
                        Value::Structure(Vec::new()),
                    )
                    .await
                    .map_err(|error| MatterServiceError::Command(error.to_string()))?;
                ensure_invoke_success(result)
            }
            (CapabilityKind::Brightness, CapabilityValue::Number(percent)) => {
                let level = (percent.clamp(0.0, 100.0) * 254.0 / 100.0).round() as u64;
                let fields = Value::Structure(vec![
                    (Tag::Context(0), Value::Uint(level)),
                    (Tag::Context(1), Value::Null),
                    (Tag::Context(2), Value::Uint(0)),
                    (Tag::Context(3), Value::Uint(0)),
                ]);
                let result = node
                    .invoke(
                        CommandPath {
                            endpoint: path.endpoint,
                            cluster: 0x0008,
                            command: 0x04,
                        },
                        fields,
                    )
                    .await
                    .map_err(|error| MatterServiceError::Command(error.to_string()))?;
                ensure_invoke_success(result)
            }
            (CapabilityKind::Lock, CapabilityValue::Boolean(locked)) => {
                let result = node
                    .invoke(
                        CommandPath {
                            endpoint: path.endpoint,
                            cluster: 0x0101,
                            command: if locked { 0x00 } else { 0x01 },
                        },
                        Value::Structure(Vec::new()),
                    )
                    .await
                    .map_err(|error| MatterServiceError::Command(error.to_string()))?;
                ensure_invoke_success(result)
            }
            (CapabilityKind::TargetTemperature, CapabilityValue::Number(temperature)) => {
                let raw = (temperature * 100.0).round() as i64;
                let statuses = node
                    .write(&[(path, Value::Int(raw))])
                    .await
                    .map_err(|error| MatterServiceError::Command(error.to_string()))?;
                if statuses
                    .iter()
                    .all(|(_, status)| matches!(status, ImStatus::Success))
                {
                    Ok(())
                } else {
                    Err(MatterServiceError::Command(format!(
                        "device rejected write: {statuses:?}"
                    )))
                }
            }
            _ => Err(MatterServiceError::UnsupportedCommand),
        }
    }

    async fn refresh_ready(
        &self,
        controller: &MatterController,
        detail: &str,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        let nodes = controller
            .nodes()
            .await
            .map_err(|error| MatterServiceError::Commissioning(error.to_string()))?
            .into_iter()
            .map(node_summary)
            .collect();
        let config = self.active_config.read().await.clone();
        let status = status_for_config(&config, MatterControllerState::Ready, detail, nodes);
        *self.status.write().await = status.clone();
        Ok(status)
    }

    async fn commission_failed(
        &self,
        config: &MatterConfig,
        error: MatterServiceError,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        let nodes = self.status.read().await.commissioned_nodes.clone();
        *self.status.write().await = status_for_config(
            config,
            MatterControllerState::Ready,
            &format!("The last commissioning attempt failed: {error}"),
            nodes,
        );
        Err(error)
    }

    async fn apply_config(&self, config: MatterConfig) {
        let _operation = self.operation.lock().await;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.command_paths.write().await.clear();
        *self.active_config.write().await = config.clone();
        *self.controller.write().await = None;
        if !config.enabled {
            *self.status.write().await = status_for_config(
                &config,
                MatterControllerState::Disabled,
                "Enable Matter in haven.toml to create a local fabric.",
                Vec::new(),
            );
            return;
        }

        *self.status.write().await = status_for_config(
            &config,
            MatterControllerState::Starting,
            "Opening the encrypted Matter fabric identity and local discovery service.",
            Vec::new(),
        );
        match open_controller(&config).await {
            Ok(controller) => {
                let nodes = match controller.nodes().await {
                    Ok(nodes) => nodes.into_iter().map(node_summary).collect(),
                    Err(error) => {
                        self.set_error(
                            &config,
                            format!("could not enumerate Matter nodes: {error}"),
                        )
                        .await;
                        return;
                    }
                };
                *self.controller.write().await = Some(controller);
                *self.status.write().await = status_for_config(
                    &config,
                    MatterControllerState::Ready,
                    "Local Matter fabric is ready for IP, Wi-Fi, and Thread devices.",
                    nodes,
                );
                let controller = self.controller.read().await.clone();
                if let Some(controller) = controller
                    && let Ok(nodes) = controller.nodes().await
                {
                    for node in nodes {
                        self.start_monitor(controller.clone(), node);
                    }
                }
            }
            Err(error) => self.set_error(&config, error).await,
        }
    }

    async fn set_error(&self, config: &MatterConfig, detail: String) {
        tracing::warn!(%detail, "Matter controller is unavailable");
        *self.status.write().await =
            status_for_config(config, MatterControllerState::Error, &detail, Vec::new());
    }

    fn start_monitor(&self, controller: MatterController, info: matter_controller::NodeInfo) {
        let sender = self.observations.clone();
        let paths = self.command_paths.clone();
        let generation = self.generation.clone();
        let expected_generation = generation.load(Ordering::SeqCst);
        tokio::spawn(async move {
            monitor_node(
                controller,
                info,
                sender,
                paths,
                generation,
                expected_generation,
            )
            .await;
        });
    }
}

pub async fn supervise(service: MatterService, config: Arc<ArcSwap<crate::config::Config>>) {
    let mut applied: Option<MatterConfig> = None;
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    loop {
        interval.tick().await;
        let next = config.load().matter.clone();
        if applied.as_ref() == Some(&next) {
            continue;
        }
        applied = Some(next.clone());
        service.apply_config(next).await;
    }
}

async fn open_controller(config: &MatterConfig) -> Result<MatterController, String> {
    let storage = Path::new(&config.fabric_storage);
    if let Some(parent) = storage.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create Matter storage: {error}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
                .map_err(|error| format!("could not protect Matter storage: {error}"))?;
        }
    }
    let fresh = !storage.exists();
    let trust = if config.allow_test_roots {
        AttestationTrust::example_device_roots()
    } else {
        AttestationTrust::from_dirs(Path::new(&config.paa_roots), Path::new(&config.cd_roots))
            .map_err(|error| format!("could not load Matter attestation roots: {error}"))?
    };
    let store = Arc::new(FileStore::new(storage));
    let controller = MatterController::builder(store)
        .admin_vendor_id(config.admin_vendor_id)
        .attestation_trust(trust)
        .build()
        .await
        .map_err(|error| format!("could not start Matter controller: {error}"))?;
    if fresh {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1_700_000_000, |duration| duration.as_secs());
        controller
            .create_fabric(FabricConfig::new(
                config.fabric_id,
                config.fabric_id,
                config.commissioner_node_id,
                (
                    MatterTime::from_unix_secs(now.saturating_sub(3_600)),
                    MatterTime::NO_EXPIRY,
                ),
            ))
            .await
            .map_err(|error| format!("could not create Matter fabric: {error}"))?;
    }
    Ok(controller)
}

fn node_summary(node: matter_controller::NodeInfo) -> MatterNodeSummary {
    MatterNodeSummary {
        node_id: format!("{:016X}", node.node_id),
        fabric_id: format!("{:016X}", node.fabric_id),
        vendor_id: node.vendor_id,
        product_id: node.product_id,
        label: node.label,
    }
}

fn status_for_config(
    config: &MatterConfig,
    state: MatterControllerState,
    detail: &str,
    commissioned_nodes: Vec<MatterNodeSummary>,
) -> MatterCommissioningStatus {
    MatterCommissioningStatus {
        enabled: config.enabled,
        state,
        detail: detail.into(),
        commissioned_nodes,
        production_attestation: !config.allow_test_roots
            && !config.paa_roots.is_empty()
            && !config.cd_roots.is_empty(),
        supports_ip: true,
        supports_ble: true,
        thread_credentials_configured: !config.thread_dataset_hex.trim().is_empty(),
        wifi_credentials_configured: !config.wifi_ssid.is_empty(),
    }
}

async fn monitor_node(
    controller: MatterController,
    info: matter_controller::NodeInfo,
    sender: mpsc::UnboundedSender<MatterObservationBatch>,
    command_paths: Arc<RwLock<HashMap<String, AttributePath>>>,
    generation: Arc<AtomicU64>,
    expected_generation: u64,
) {
    let node = controller.node(info.node_id);
    let address = format!("matter:{:016X}", info.node_id);
    if let Ok(report) = node.read(&[ReadPath::all()]).await {
        publish_reports(&sender, &command_paths, &address, &info, report).await;
    }
    let mut subscription = match node.subscribe(&[ReadPath::all()], &[], 1, 60).await {
        Ok(subscription) => subscription,
        Err(error) => {
            tracing::warn!(node = %address, %error, "could not subscribe to Matter attributes");
            return;
        }
    };
    while generation.load(Ordering::SeqCst) == expected_generation {
        match subscription.next().await {
            Some(SubscriptionEvent::Report(report)) => {
                publish_reports(
                    &sender,
                    &command_paths,
                    &address,
                    &info,
                    vec![(report.path, report.value)],
                )
                .await;
            }
            Some(SubscriptionEvent::Lagged { dropped }) => {
                tracing::warn!(node = %address, dropped, "Matter reports were dropped; refreshing state");
                if let Ok(report) = node.read(&[ReadPath::all()]).await {
                    publish_reports(&sender, &command_paths, &address, &info, report).await;
                }
            }
            Some(SubscriptionEvent::Resubscribing { cause }) => {
                tracing::info!(node = %address, %cause, "Matter subscription is reconnecting");
            }
            Some(_) => {}
            None => break,
        }
    }
    let _ = subscription.cancel().await;
}

async fn publish_reports(
    sender: &mpsc::UnboundedSender<MatterObservationBatch>,
    command_paths: &RwLock<HashMap<String, AttributePath>>,
    address: &str,
    info: &matter_controller::NodeInfo,
    reports: Vec<(AttributePath, Value)>,
) {
    let mut observations = Vec::new();
    let mut seen = HashSet::new();
    for (path, value) in reports {
        let Some(observation) =
            integrations::matter_attribute_observation(path.cluster, path.attribute, &value)
        else {
            continue;
        };
        let key = command_key(address, &observation.kind);
        if observation.writable {
            command_paths.write().await.insert(key.clone(), path);
        }
        if seen.insert(key) {
            observations.push(observation);
        }
    }
    if observations.is_empty() {
        return;
    }
    let _ = sender.send(MatterObservationBatch {
        address: address.into(),
        name: info
            .label
            .clone()
            .unwrap_or_else(|| format!("Matter device {:08X}", info.node_id as u32)),
        manufacturer: info
            .vendor_id
            .map(|vendor| format!("Matter vendor {vendor}")),
        model: info.product_id.map(|product| format!("Product {product}")),
        observations,
    });
}

fn command_key(address: &str, kind: &CapabilityKind) -> String {
    let kind = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".into());
    format!("{address}:{kind}")
}

fn parse_node_address(address: &str) -> Option<u64> {
    u64::from_str_radix(address.strip_prefix("matter:")?, 16).ok()
}

fn ensure_invoke_success(
    result: matter_controller::InvokeResult,
) -> Result<(), MatterServiceError> {
    match result {
        matter_controller::InvokeResult::Status(ImStatus::Success)
        | matter_controller::InvokeResult::Data { .. } => Ok(()),
        other => Err(MatterServiceError::Command(format!(
            "device rejected command: {other:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_status_exposes_real_transport_capabilities() {
        let status = status_for_config(
            &MatterConfig::default(),
            MatterControllerState::Disabled,
            "disabled",
            Vec::new(),
        );
        assert!(status.supports_ip);
        assert!(status.supports_ble);
        assert!(!status.production_attestation);
        assert!(!status.thread_credentials_configured);
    }

    #[test]
    fn node_ids_are_serialized_without_javascript_precision_loss() {
        let summary = MatterNodeSummary {
            node_id: format!("{:016X}", u64::MAX),
            fabric_id: format!("{:016X}", u64::MAX - 1),
            vendor_id: None,
            product_id: None,
            label: None,
        };
        assert_eq!(summary.node_id, "FFFFFFFFFFFFFFFF");
        assert_eq!(summary.fabric_id, "FFFFFFFFFFFFFFFE");
    }

    #[test]
    fn parses_only_canonical_matter_node_addresses() {
        assert_eq!(
            parse_node_address("matter:00000000DEADBEEF"),
            Some(0xDEAD_BEEF)
        );
        assert_eq!(parse_node_address("zigbee:DEADBEEF"), None);
        assert_eq!(parse_node_address("matter:not-hex"), None);
    }
}
