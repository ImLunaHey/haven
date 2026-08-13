use crate::{config::MatterConfig, integrations};
use arc_swap::ArcSwap;
use matter_controller::{
    AttestationTrust, AttributePath, FabricConfig, FileStore, MatterController, MatterTime,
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
    observations: mpsc::UnboundedSender<MatterRuntimeEvent>,
    command_paths: Arc<RwLock<HashMap<String, AttributePath>>>,
    live_subscriptions: Arc<RwLock<HashSet<String>>>,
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
    #[error("Matter discovery failed: {0}")]
    Discovery(String),
    #[error("this Matter capability cannot be controlled")]
    UnsupportedCommand,
    #[error("Matter command failed: {0}")]
    Command(String),
}

impl MatterService {
    pub fn new(
        config: &MatterConfig,
        observations: mpsc::UnboundedSender<MatterRuntimeEvent>,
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
            live_subscriptions: Arc::new(RwLock::new(HashSet::new())),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn status(&self) -> MatterCommissioningStatus {
        let status = self.status.read().await.clone();
        let live_subscriptions = self.live_subscriptions.read().await;
        status_with_subscription_health(status, &live_subscriptions)
    }

    pub async fn health_state(&self) -> &'static str {
        let status = self.status().await;
        match status.state {
            MatterControllerState::Disabled => "disabled",
            MatterControllerState::Starting | MatterControllerState::Commissioning => "starting",
            MatterControllerState::Error => "error",
            MatterControllerState::Ready if status.recording_healthy => "ready",
            MatterControllerState::Ready => "degraded",
        }
    }

    async fn apply_config(&self, config: MatterConfig) {
        let _operation = self.operation.lock().await;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.command_paths.write().await.clear();
        self.live_subscriptions.write().await.clear();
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
}

mod monitor;
pub(crate) use monitor::RuntimeEvent as MatterRuntimeEvent;
mod commands;
mod metadata;
mod models;
pub(crate) use models::*;
mod read_plan;
mod subscription;
use commands::command_key;
mod commissioning;
mod discovery;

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
    let recording_healthy = commissioned_nodes.is_empty();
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
        live_subscriptions: 0,
        required_subscriptions: 0,
        recording_healthy,
    }
}

fn status_with_subscription_health(
    mut status: MatterCommissioningStatus,
    live_subscriptions: &HashSet<String>,
) -> MatterCommissioningStatus {
    if status.state != MatterControllerState::Ready {
        return status;
    }
    let required_nodes = status
        .commissioned_nodes
        .iter()
        .filter(|node| read_plan::requires_continuous_subscription(node.vendor_id, node.product_id))
        .collect::<Vec<_>>();
    let live_required = required_nodes
        .iter()
        .filter(|node| live_subscriptions.contains(&format!("matter:{}", node.node_id)))
        .count();
    let required = required_nodes.len();
    status.live_subscriptions = live_required;
    status.required_subscriptions = required;
    status.recording_healthy = live_required == required;
    if required > 0 {
        status.detail = if status.recording_healthy {
            format!(
                "Matter fabric is ready and all {required} continuously reporting device subscriptions are live."
            )
        } else {
            format!(
                "Matter fabric is ready, but only {live_required} of {required} continuously reporting device subscriptions are live."
            )
        };
    }
    status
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
    fn ready_fabric_is_degraded_until_commissioned_nodes_are_recording() {
        let node = MatterNodeSummary {
            node_id: "0000000000000001".into(),
            fabric_id: "0000000000000001".into(),
            vendor_id: None,
            product_id: None,
            label: None,
        };
        let status = status_for_config(
            &MatterConfig::default(),
            MatterControllerState::Ready,
            "fabric ready",
            vec![node],
        );

        let degraded = status_with_subscription_health(status.clone(), &HashSet::new());
        assert!(!degraded.recording_healthy);
        assert_eq!(degraded.live_subscriptions, 0);
        assert!(degraded.detail.contains("only 0 of 1"));

        let ready = status_with_subscription_health(
            status,
            &HashSet::from(["matter:0000000000000001".into()]),
        );
        assert!(ready.recording_healthy);
        assert!(ready.detail.contains("all 1"));
    }

    #[test]
    fn sleepy_nodes_do_not_make_continuous_recording_health_permanently_degraded() {
        let status = status_for_config(
            &MatterConfig::default(),
            MatterControllerState::Ready,
            "fabric ready",
            vec![MatterNodeSummary {
                node_id: "0000000000000004".into(),
                fabric_id: "0000000000000001".into(),
                vendor_id: Some(0x117C),
                product_id: Some(0x8000),
                label: Some("Sleepy controller".into()),
            }],
        );

        let ready = status_with_subscription_health(status, &HashSet::new());

        assert!(ready.recording_healthy);
        assert_eq!(ready.required_subscriptions, 0);
    }
}
