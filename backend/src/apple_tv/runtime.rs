use super::{
    AppleTvControllerState, AppleTvControllerStatus, AppleTvDevice, AppleTvService, AppleTvState,
    ControllerRequest, address, observations,
};
use crate::{
    AppState,
    config::AppleTvConfig,
    domain::RealtimeEvent,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
};
use arc_swap::ArcSwap;
use haven_apple_tv::{Client, CredentialStore, Device, PairingSession, Protocol};
use std::{collections::HashMap, path::Path, sync::Arc, time::Duration};
use tokio::sync::mpsc;

pub(crate) async fn supervise(
    state: AppState,
    service: AppleTvService,
    config: Arc<ArcSwap<crate::config::Config>>,
    mut requests: mpsc::UnboundedReceiver<ControllerRequest>,
) {
    loop {
        let active = config.load().apple_tv.clone();
        if !active.enabled {
            disable(&service).await;
            reject_until_enabled(&config, &active, &mut requests).await;
            continue;
        }
        set_starting(&service).await;
        if let Err(error) = run_native(&state, &service, &config, &active, &mut requests).await {
            tracing::warn!(%error, "native Apple TV controller stopped");
            set_error(&service, error).await;
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    }
}

async fn run_native(
    state: &AppState,
    service: &AppleTvService,
    config: &Arc<ArcSwap<crate::config::Config>>,
    active: &AppleTvConfig,
    requests: &mut mpsc::UnboundedReceiver<ControllerRequest>,
) -> Result<(), String> {
    let legacy = legacy_store_path(&active.pairing_storage);
    let mut store = CredentialStore::load_with_legacy_import(&active.pairing_storage, &legacy)
        .await
        .map_err(|error| error.to_string())?;
    let mut native_devices = HashMap::<String, Device>::new();
    let mut pairings = HashMap::<String, PairingSession>::new();
    let mut scan = tokio::time::interval(Duration::from_secs(active.scan_seconds));
    scan.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut config_tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            _ = scan.tick() => {
                if let Err(error) = scan_once(state, service, active, &store, &mut native_devices).await {
                    set_degraded(service, error).await;
                }
            }
            request = requests.recv() => {
                let Some(request) = request else { return Err("Apple TV request channel closed".into()); };
                super::requests::handle(request, state, service, &mut store, &mut native_devices, &mut pairings).await;
            }
            _ = config_tick.tick() => {
                if &config.load().apple_tv != active { return Ok(()); }
            }
        }
    }
}

async fn scan_once(
    state: &AppState,
    service: &AppleTvService,
    config: &AppleTvConfig,
    store: &CredentialStore,
    native_devices: &mut HashMap<String, Device>,
) -> Result<(), String> {
    {
        let mut status = service.state.write().await;
        status.status = AppleTvControllerStatus::Discovering;
        status.detail =
            "Looking for Apple TV and HomePod devices with native Bonjour discovery.".into();
    }
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
    let mut discovered = haven_apple_tv::discover(Duration::from_secs(config.search_seconds))
        .await
        .map_err(|error| error.to_string())?;
    store.apply_to(&mut discovered);
    *native_devices = discovered
        .iter()
        .cloned()
        .map(|device| (device.identifier.to_ascii_lowercase(), device))
        .collect();
    let devices = discovered
        .iter()
        .map(AppleTvDevice::from)
        .collect::<Vec<_>>();
    *service.devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (device.identifier.clone(), device))
        .collect();
    let paired = devices
        .iter()
        .filter(|device| {
            device
                .services
                .iter()
                .any(|item| item.protocol == "companion" && item.paired)
        })
        .count();
    *service.state.write().await = AppleTvControllerState {
        enabled: true,
        status: if devices.is_empty() || paired > 0 {
            AppleTvControllerStatus::Ready
        } else {
            AppleTvControllerStatus::Degraded
        },
        detail: discovery_detail(devices.len(), paired),
        devices,
    };
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
    for device in &discovered {
        if device
            .service(Protocol::Companion)
            .is_some_and(|service| service.paired)
        {
            observe_device(state, service, store, device).await;
        }
    }
    Ok(())
}

pub(super) async fn observe_device(
    state: &AppState,
    service: &AppleTvService,
    store: &CredentialStore,
    device: &Device,
) {
    let identifier = device.identifier.clone();
    match Client::connect(device, store).await {
        Ok(mut client) => match client.snapshot().await {
            Ok(snapshot) => {
                let mapped = AppleTvDevice::from(device);
                let state_snapshot = AppleTvState {
                    device: mapped.clone(),
                    available: true,
                    power: snapshot.power,
                    playback: "idle".into(),
                    media_type: None,
                    title: None,
                    artist: None,
                    album: None,
                    series_name: None,
                    position_seconds: None,
                    duration_seconds: None,
                    app_name: Some("Unknown".into()),
                    app_identifier: None,
                    volume: snapshot.volume,
                    apps: snapshot
                        .apps
                        .into_iter()
                        .map(|app| super::AppleTvApp {
                            name: app.name,
                            identifier: app.identifier,
                        })
                        .collect(),
                    features: native_features(),
                };
                service
                    .snapshots
                    .write()
                    .await
                    .insert(identifier.clone(), state_snapshot.clone());
                ingest_observations_with_metadata(
                    state,
                    &address(&identifier),
                    &mapped.name,
                    "apple_tv",
                    None,
                    Some("Apple".into()),
                    Some(mapped.model.clone()),
                    observations(&state_snapshot),
                )
                .await;
            }
            Err(error) => mark_unavailable(state, &identifier, &error.to_string()).await,
        },
        Err(error) => mark_unavailable(state, &identifier, &error.to_string()).await,
    }
}

fn native_features() -> Vec<String> {
    [
        "turnon",
        "turnoff",
        "play",
        "pause",
        "next",
        "previous",
        "select",
        "setvolume",
        "launchapp",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn discovery_detail(found: usize, paired: usize) -> String {
    match (found, paired) {
        (0, _) => "No Apple TV or HomePod devices answered on this network segment.".into(),
        (found, 0) => format!(
            "Found {found} Apple media device{} waiting for pairing.",
            if found == 1 { "" } else { "s" }
        ),
        (found, paired) => format!(
            "Found {found} Apple media device{}; {paired} paired for Haven's native Rust remote control.",
            if found == 1 { "" } else { "s" }
        ),
    }
}

fn legacy_store_path(native: &str) -> std::path::PathBuf {
    let path = Path::new(native);
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join("apple-tv.json")
}

async fn mark_unavailable(state: &AppState, identifier: &str, error: &str) {
    tracing::debug!(%identifier, %error, "Apple media device unavailable");
    ingest_availability(state, &address(identifier), false, "apple_tv").await;
}

async fn disable(service: &AppleTvService) {
    service.devices.write().await.clear();
    service.snapshots.write().await.clear();
    *service.state.write().await = AppleTvControllerState::disabled();
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn set_starting(service: &AppleTvService) {
    *service.state.write().await = AppleTvControllerState {
        enabled: true,
        status: AppleTvControllerStatus::Starting,
        detail: "Starting Haven's native Rust Apple TV controller.".into(),
        devices: Vec::new(),
    };
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn set_degraded(service: &AppleTvService, error: String) {
    let mut status = service.state.write().await;
    status.status = AppleTvControllerStatus::Degraded;
    status.detail = format!("Native Apple TV discovery failed: {error}");
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn set_error(service: &AppleTvService, error: String) {
    let mut status = service.state.write().await;
    status.enabled = true;
    status.status = AppleTvControllerStatus::Error;
    status.detail = error;
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn reject_until_enabled(
    config: &Arc<ArcSwap<crate::config::Config>>,
    current: &AppleTvConfig,
    requests: &mut mpsc::UnboundedReceiver<ControllerRequest>,
) {
    loop {
        tokio::select! {
            request = requests.recv() => if let Some(request) = request { reject(request, "Apple TV integration is disabled"); },
            _ = tokio::time::sleep(Duration::from_secs(1)) => if &config.load().apple_tv != current { return; },
        }
    }
}

fn reject(request: ControllerRequest, reason: &str) {
    match request {
        ControllerRequest::PairStart { response, .. } => {
            let _ = response.send(Err(reason.to_owned()));
        }
        ControllerRequest::PairFinish { response, .. } => {
            let _ = response.send(Err(reason.to_owned()));
        }
        ControllerRequest::Forget { response, .. } => {
            let _ = response.send(Err(reason.to_owned()));
        }
        ControllerRequest::Command { response, .. } => {
            let _ = response.send(Err(reason.to_owned()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_summary_names_the_native_controller() {
        assert!(discovery_detail(1, 1).contains("native Rust remote control"));
    }
}
