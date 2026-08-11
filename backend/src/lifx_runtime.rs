use crate::{
    AppState,
    config::LifxConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::lifx,
};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;

pub(crate) async fn lifx_adapter(state: AppState) {
    let mut previous = None;
    let mut addresses = HashMap::<String, String>::new();
    let mut last_poll = None;
    let mut last_scan = None;
    let mut discovered = Vec::new();
    loop {
        let config = state.config.load().lifx.clone();
        if previous.as_ref() != Some(&config) {
            reconcile(&state, &config, &mut addresses).await;
            previous = Some(config.clone());
            last_poll = None;
            last_scan = None;
        }
        if !config.enabled {
            *state.lifx_status.write().await = "disabled".into();
        } else if config.devices.is_empty() && !config.discovery_enabled {
            *state.lifx_status.write().await = "unconfigured".into();
        } else {
            if config.discovery_enabled
                && last_scan.is_none_or(|last: Instant| {
                    last.elapsed() >= Duration::from_secs(config.scan_seconds)
                })
            {
                last_scan = Some(Instant::now());
                match lifx::discover(&config).await {
                    Ok(found) => discovered = found,
                    Err(error) => tracing::warn!(%error, "LIFX discovery failed"),
                }
            }
            let devices = merged_devices(&config.devices, &discovered);
            reconcile_active_devices(&state, &devices, &mut addresses).await;
            if last_poll.is_none_or(|last: Instant| {
                last.elapsed() >= Duration::from_secs(config.poll_seconds)
            }) {
                last_poll = Some(Instant::now());
                let failures = poll_all(&state, &config, &devices, &mut addresses).await;
                *state.lifx_status.write().await = poll_status(failures, devices.len()).into();
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll_all(
    state: &AppState,
    config: &LifxConfig,
    devices: &[crate::config::LifxDeviceConfig],
    addresses: &mut HashMap<String, String>,
) -> usize {
    let mut failures = 0;
    for device in devices {
        let result = match lifx::client(device, config) {
            Ok(client) => lifx::observe(&client, device).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(observation) => {
                ingest_observations_with_metadata(
                    state,
                    &observation.batch.address,
                    &observation.batch.name,
                    "lifx",
                    None,
                    Some(observation.profile.vendor_name),
                    Some(observation.profile.product_name),
                    observation.batch.observations,
                )
                .await;
                addresses.insert(device.id.clone(), observation.batch.address);
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.id, %error, "LIFX poll failed");
                if let Some(address) = addresses.get(&device.id) {
                    ingest_availability(state, address, false, "lifx").await;
                }
            }
        }
    }
    failures
}

fn merged_devices(
    configured: &[crate::config::LifxDeviceConfig],
    discovered: &[crate::config::LifxDeviceConfig],
) -> Vec<crate::config::LifxDeviceConfig> {
    let configured_targets = configured
        .iter()
        .map(|device| device.target.to_ascii_lowercase())
        .collect::<HashSet<_>>();
    configured
        .iter()
        .cloned()
        .chain(
            discovered
                .iter()
                .filter(|device| !configured_targets.contains(&device.target.to_ascii_lowercase()))
                .cloned(),
        )
        .collect()
}

async fn reconcile_active_devices(
    state: &AppState,
    devices: &[crate::config::LifxDeviceConfig],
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
        ingest_availability(state, &address, false, "lifx").await;
    }
}

async fn reconcile(state: &AppState, config: &LifxConfig, addresses: &mut HashMap<String, String>) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    addresses.retain(|id, _| configured.contains(id));
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "lifx"
            || lifx::parse_address(&discovery.address).is_ok_and(|id| configured.contains(id))
    });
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
    fn configured_target_overrides_automatic_discovery() {
        let configured = crate::config::LifxDeviceConfig {
            id: "floor".into(),
            name: "Floor lamp".into(),
            host: "10.0.0.61".into(),
            port: 56_700,
            target: "d0:73:d5:12:34:56".into(),
            relay_count: None,
        };
        let discovered = crate::config::LifxDeviceConfig {
            id: "auto-d073d5123456".into(),
            name: "LIFX 123456".into(),
            host: "10.0.0.61".into(),
            port: 56_700,
            target: "d0:73:d5:12:34:56".into(),
            relay_count: None,
        };
        assert_eq!(
            merged_devices(std::slice::from_ref(&configured), &[discovered]),
            [configured]
        );
    }
}
