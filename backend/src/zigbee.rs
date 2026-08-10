use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use crate::{
    config::{Config, ZigbeeConfig},
    domain::{
        CapabilityKind, CapabilityValue, RealtimeEvent, ZigbeeCommissioningStatus,
        ZigbeeDiagnostics, ZigbeeNetworkBackup, ZigbeeOtaState, ZigbeeOtaStatus,
    },
    integrations::DiscoveredDevice,
};
use apis_saltans_coordinator::{Coordinator, Ota, OtaImage};
use apis_saltans_hw::core;
use arc_swap::ArcSwap;
use chrono::Utc;
use tokio::{
    sync::{RwLock, broadcast, mpsc, oneshot},
    task::JoinHandle,
};

mod network_backup;
pub use network_backup::NetworkBackupError;
use network_backup::network_credentials;
mod attributes;
mod commissioning;
pub use commissioning::{CreateNetworkError, RestoreNetworkError, StartCommissioningError};
mod commands;
mod device_lifecycle;
mod events;
mod ota;
mod quirks;
use quirks::ZigbeeQuirk;
mod reporting;
mod runtime_event;
pub(crate) use runtime_event::{ObservationBatch, RuntimeEvent};
mod service;
mod transport;

const COORDINATOR_ENDPOINT: u8 = 1;

#[derive(Clone, Debug)]
enum NetworkStartup {
    Create(ZigbeeNetworkBackup),
    Restore(ZigbeeNetworkBackup),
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

pub async fn supervise(
    service: ZigbeeService,
    config: Arc<ArcSwap<Config>>,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<RuntimeEvent>,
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
                transport::run(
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
    commands::execute(coordinator, &target, kind, value).await
}
