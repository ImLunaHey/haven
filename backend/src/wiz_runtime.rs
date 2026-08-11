use crate::{
    AppState,
    config::WizConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::wiz,
};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;

pub(crate) async fn wiz_adapter(state: AppState) {
    let mut previous = None;
    let mut addresses = HashMap::<String, String>::new();
    let mut discovered = Vec::new();
    let mut last_poll = None;
    let mut last_scan = None;
    let mut push = None;
    let mut last_push_attempt = None;
    let mut last_registration = None;
    let mut systems = HashMap::<String, Value>::new();
    loop {
        let config = state.config.load().wiz.clone();
        if previous.as_ref() != Some(&config) {
            reconcile(&state, &config, &mut addresses).await;
            previous = Some(config.clone());
            last_poll = None;
            last_scan = None;
            push = None;
            last_push_attempt = None;
            last_registration = None;
            systems.clear();
        }
        if !config.enabled {
            *state.wiz_status.write().await = "disabled".into();
        } else if config.devices.is_empty() && !config.discovery_enabled {
            *state.wiz_status.write().await = "unconfigured".into();
        } else {
            if config.discovery_enabled
                && last_scan.is_none_or(|last: Instant| {
                    last.elapsed() >= Duration::from_secs(config.scan_seconds)
                })
            {
                last_scan = Some(Instant::now());
                match wiz::discover(&config).await {
                    Ok(found) => discovered = found,
                    Err(error) => tracing::warn!(%error, "WiZ discovery failed"),
                }
            }
            let devices = merged_devices(&config.devices, &discovered);
            reconcile_active_devices(&state, &devices, &mut addresses).await;
            if !devices.is_empty()
                && push.is_none()
                && last_push_attempt
                    .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(60))
            {
                last_push_attempt = Some(Instant::now());
                match wiz::PushListener::bind().await {
                    Ok(listener) => push = Some(listener),
                    Err(error) => {
                        tracing::warn!(%error, "WiZ push listener unavailable; polling remains active")
                    }
                }
            }
            if let Some(listener) = push.as_mut()
                && last_registration
                    .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(20))
            {
                last_registration = Some(Instant::now());
                if let Err(error) = listener.register(&devices).await {
                    tracing::warn!(%error, "WiZ push registration failed; polling remains active");
                }
            }
            if last_poll.is_none_or(|last: Instant| {
                last.elapsed() >= Duration::from_secs(config.poll_seconds)
            }) {
                last_poll = Some(Instant::now());
                let failures =
                    poll_all(&state, &config, &devices, &mut addresses, &mut systems).await;
                *state.wiz_status.write().await = poll_status(failures, devices.len()).into();
            }
            if let Some(listener) = push.as_ref() {
                match listener.receive(Duration::from_secs(1)).await {
                    Ok(Some(update)) => {
                        ingest_push(&state, &devices, &systems, update).await;
                        *state.wiz_status.write().await = "connected".into();
                    }
                    Ok(None) => {}
                    Err(error) => tracing::warn!(%error, "WiZ push receive failed"),
                }
                continue;
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll_all(
    state: &AppState,
    config: &WizConfig,
    devices: &[crate::config::WizDeviceConfig],
    addresses: &mut HashMap<String, String>,
    systems: &mut HashMap<String, Value>,
) -> usize {
    let mut failures = 0;
    for device in devices {
        let result = match wiz::client(device, config) {
            Ok(client) => wiz::observe(&client, device).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(observation) => {
                if let Some(system) = observation.system {
                    systems.insert(device.id.clone(), system);
                }
                ingest_observations_with_metadata(
                    state,
                    &observation.batch.address,
                    &observation.batch.name,
                    "wiz",
                    None,
                    Some("WiZ".into()),
                    observation.model,
                    observation.batch.observations,
                )
                .await;
                addresses.insert(device.id.clone(), observation.batch.address);
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.id, %error, "WiZ poll failed");
                if let Some(address) = addresses.get(&device.id) {
                    ingest_availability(state, address, false, "wiz").await;
                }
            }
        }
    }
    failures
}

async fn ingest_push(
    state: &AppState,
    devices: &[crate::config::WizDeviceConfig],
    systems: &HashMap<String, Value>,
    update: wiz::PushUpdate,
) {
    let Some(device) = devices.iter().find(|device| device.id == update.device_id) else {
        return;
    };
    let batch = wiz::map_state(device, &update.state, systems.get(&device.id));
    ingest_observations_with_metadata(
        state,
        &batch.address,
        &batch.name,
        "wiz",
        update
            .state
            .get("rssi")
            .and_then(Value::as_i64)
            .and_then(|value| i16::try_from(value).ok()),
        Some("WiZ".into()),
        None,
        batch.observations,
    )
    .await;
}

fn merged_devices(
    configured: &[crate::config::WizDeviceConfig],
    discovered: &[crate::config::WizDeviceConfig],
) -> Vec<crate::config::WizDeviceConfig> {
    let configured_hosts = configured
        .iter()
        .map(|device| device.host.as_str())
        .collect::<HashSet<_>>();
    configured
        .iter()
        .cloned()
        .chain(
            discovered
                .iter()
                .filter(|device| !configured_hosts.contains(device.host.as_str()))
                .cloned(),
        )
        .collect()
}

async fn reconcile(state: &AppState, config: &WizConfig, addresses: &mut HashMap<String, String>) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    addresses.retain(|id, _| configured.contains(id));
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "wiz"
            || wiz::parse_address(&discovery.address).is_ok_and(|id| configured.contains(id))
    });
}

async fn reconcile_active_devices(
    state: &AppState,
    devices: &[crate::config::WizDeviceConfig],
    addresses: &mut HashMap<String, String>,
) {
    let active = devices
        .iter()
        .map(|device| device.id.as_str())
        .collect::<HashSet<_>>();
    let removed = addresses
        .iter()
        .filter(|(id, _)| !active.contains(id.as_str()))
        .map(|(id, address)| (id.clone(), address.clone()))
        .collect::<Vec<_>>();
    for (id, address) in removed {
        addresses.remove(&id);
        ingest_availability(state, &address, false, "wiz").await;
    }
}

fn poll_status(failures: usize, total: usize) -> &'static str {
    if total == 0 {
        return "empty";
    }
    match failures {
        0 => "connected",
        count if count == total => "error",
        _ => "degraded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_distinguishes_partial_outages() {
        assert_eq!(poll_status(0, 0), "empty");
        assert_eq!(poll_status(0, 2), "connected");
        assert_eq!(poll_status(1, 2), "degraded");
        assert_eq!(poll_status(2, 2), "error");
    }

    #[test]
    fn explicit_devices_override_automatically_discovered_hosts() {
        let configured = crate::config::WizDeviceConfig {
            id: "floor".into(),
            name: "Floor lamp".into(),
            host: "10.0.0.8".into(),
            port: 38_899,
        };
        let discovered = crate::config::WizDeviceConfig {
            id: "auto-aabbccddeeff".into(),
            name: "WiZ DDEEFF".into(),
            host: "10.0.0.8".into(),
            port: 38_899,
        };
        let merged = merged_devices(std::slice::from_ref(&configured), &[discovered]);
        assert_eq!(merged, [configured]);
    }
}
