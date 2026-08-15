use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::DateTime;
use tokio::sync::RwLock;

use crate::{
    AppState, DeviceControlPolicy, RealtimeEvent,
    config::NukiConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::nuki::{self, DeviceSnapshot, StateSnapshot},
};

const PROTOCOL: &str = "nuki";

#[derive(Clone)]
pub(crate) struct NukiRuntimeState {
    pub(crate) status: Arc<RwLock<String>>,
    pub(crate) devices: Arc<RwLock<HashMap<String, DeviceSnapshot>>>,
    pub(crate) clients: Arc<RwLock<HashMap<String, Arc<nuki::Client>>>>,
}

impl Default for NukiRuntimeState {
    fn default() -> Self {
        Self {
            status: Arc::new(RwLock::new("disabled".into())),
            devices: Arc::new(RwLock::new(HashMap::new())),
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

pub(crate) async fn nuki_adapter(state: AppState) {
    let mut previous: Option<NukiConfig> = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().nuki.clone();
        let changed = previous.as_ref() != Some(&config);
        if changed {
            if let Some(old) = previous.as_ref() {
                remove_stale_callbacks(old, &config).await;
            }
            clear_discovery(&state).await;
            state.nuki.clients.write().await.clear();
            last_poll = None;
        }
        previous = Some(config.clone());
        if !config.enabled {
            *state.nuki.status.write().await = "disabled".into();
            if changed {
                state.nuki.devices.write().await.clear();
            }
        } else if last_poll
            .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, config: &NukiConfig) {
    let mut inventory = HashMap::new();
    let mut connected_bridges = 0;
    let mut authentication_failed = false;
    let mut failures = 0;
    for bridge in &config.bridges {
        let client = match client_for(state, bridge, config.timeout_seconds).await {
            Ok(client) => client,
            Err(error) => {
                failures += 1;
                tracing::warn!(%error, bridge = %bridge.id, "Nuki bridge client setup failed");
                continue;
            }
        };
        match client.inventory().await {
            Ok(snapshot) => {
                connected_bridges += 1;
                if snapshot.skipped_devices > 0 {
                    tracing::warn!(bridge = %bridge.id, skipped = snapshot.skipped_devices, "Nuki bridge returned malformed device entries");
                }
                if let Err(error) = client.ensure_callback(&bridge.callback_url).await {
                    tracing::warn!(%error, bridge = %bridge.id, "Nuki callback registration unavailable; polling remains active");
                }
                for device in snapshot.devices {
                    let identity = device.identity();
                    if inventory.contains_key(&identity) {
                        tracing::warn!(%identity, bridge = %bridge.id, "duplicate Nuki device identity ignored");
                        continue;
                    }
                    publish(state, &device).await;
                    inventory.insert(identity, device);
                }
            }
            Err(error) => {
                failures += 1;
                authentication_failed |= matches!(error, nuki::NukiError::Authentication);
                tracing::warn!(%error, bridge = %bridge.id, "Nuki bridge refresh failed; retaining last confirmed state");
            }
        }
    }
    mark_missing_unavailable(state, &inventory).await;
    *state.nuki.devices.write().await = inventory;
    *state.nuki.status.write().await = if connected_bridges > 0 && failures == 0 {
        "connected"
    } else if connected_bridges > 0 {
        "degraded"
    } else if authentication_failed {
        "authentication_required"
    } else {
        "error"
    }
    .into();
}

pub(crate) async fn client_for(
    state: &AppState,
    bridge: &crate::config::NukiBridgeConfig,
    timeout_seconds: u64,
) -> Result<Arc<nuki::Client>, nuki::NukiError> {
    if let Some(client) = state.nuki.clients.read().await.get(&bridge.id).cloned() {
        return Ok(client);
    }
    let client = Arc::new(nuki::Client::new(bridge, timeout_seconds)?);
    let mut clients = state.nuki.clients.write().await;
    if let Some(existing) = clients.get(&bridge.id).cloned() {
        return Ok(existing);
    }
    clients.insert(bridge.id.clone(), client.clone());
    Ok(client)
}

pub(crate) async fn ingest_confirmed_device(state: &AppState, device: &DeviceSnapshot) {
    state
        .nuki
        .devices
        .write()
        .await
        .insert(device.identity(), device.clone());
    publish(state, device).await;
}

pub(crate) async fn ingest_callback(
    state: &AppState,
    bridge_config_id: &str,
    nuki_id: u64,
    device_type: Option<u8>,
    callback_state: StateSnapshot,
) -> bool {
    let updated = {
        let mut devices = state.nuki.devices.write().await;
        let device = devices.values_mut().find(|device| {
            device.bridge_config_id == bridge_config_id
                && device.nuki_id == nuki_id
                && device_type.is_none_or(|kind| kind == device.device_type)
        });
        device.and_then(|device| {
            if callback_is_stale(device.state.as_ref(), &callback_state) {
                return None;
            }
            device.merge_state(callback_state);
            Some(device.clone())
        })
    };
    if let Some(device) = updated {
        publish(state, &device).await;
        true
    } else {
        false
    }
}

async fn publish(state: &AppState, device: &DeviceSnapshot) {
    let address = nuki::device_address(device);
    ingest_observations_with_metadata(
        state,
        &address,
        &device.name,
        PROTOCOL,
        None,
        Some("Nuki".into()),
        Some(device.model().into()),
        nuki::observations(device),
    )
    .await;
    enforce_protected_control(state, &address).await;
}

async fn enforce_protected_control(state: &AppState, address: &str) {
    let changed = {
        let mut home = state.home.write().await;
        home.devices_mut()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .is_some_and(|device| {
                if matches!(
                    device.metadata.control_policy,
                    Some(DeviceControlPolicy::MonitorOnly | DeviceControlPolicy::Protected)
                ) {
                    false
                } else {
                    device.metadata.control_policy = Some(DeviceControlPolicy::Protected);
                    true
                }
            })
    };
    if changed {
        let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    }
}

async fn mark_missing_unavailable(state: &AppState, current: &HashMap<String, DeviceSnapshot>) {
    let missing = state
        .nuki
        .devices
        .read()
        .await
        .values()
        .filter(|device| !current.contains_key(&device.identity()))
        .map(nuki::device_address)
        .collect::<Vec<_>>();
    for address in missing {
        ingest_availability(state, &address, false, PROTOCOL).await;
    }
}

async fn clear_discovery(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != PROTOCOL);
}

async fn remove_stale_callbacks(previous: &NukiConfig, current: &NukiConfig) {
    for old in &previous.bridges {
        if old.callback_url.is_empty()
            || current.bridges.iter().any(|bridge| {
                bridge.id == old.id
                    && bridge.host == old.host
                    && bridge.token == old.token
                    && bridge.callback_url == old.callback_url
            })
        {
            continue;
        }
        let Ok(client) = nuki::Client::new(old, previous.timeout_seconds) else {
            continue;
        };
        if let Err(error) = client.remove_callback(&old.callback_url).await {
            tracing::warn!(%error, bridge = %old.id, "stale Nuki callback cleanup failed");
        }
    }
}

fn callback_is_stale(current: Option<&StateSnapshot>, candidate: &StateSnapshot) -> bool {
    let Some(current) = current.and_then(|state| state.timestamp.as_deref()) else {
        return false;
    };
    let Some(candidate) = candidate.timestamp.as_deref() else {
        return false;
    };
    let Ok(current) = DateTime::parse_from_rfc3339(current) else {
        return false;
    };
    let Ok(candidate) = DateTime::parse_from_rfc3339(candidate) else {
        return false;
    };
    candidate < current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callbacks_do_not_regress_newer_confirmed_state() {
        let current = StateSnapshot {
            timestamp: Some("2026-08-15T12:00:00+00:00".into()),
            ..Default::default()
        };
        let older = StateSnapshot {
            timestamp: Some("2026-08-15T11:59:59+00:00".into()),
            ..Default::default()
        };
        assert!(callback_is_stale(Some(&current), &older));
        assert!(!callback_is_stale(Some(&older), &current));
    }
}
