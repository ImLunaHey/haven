use crate::{
    AppState,
    config::WizConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::wiz,
};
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
    loop {
        let config = state.config.load().wiz.clone();
        if previous.as_ref() != Some(&config) {
            reconcile(&state, &config, &mut addresses).await;
            previous = Some(config.clone());
            last_poll = None;
            last_scan = None;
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
            if last_poll.is_none_or(|last: Instant| {
                last.elapsed() >= Duration::from_secs(config.poll_seconds)
            }) {
                last_poll = Some(Instant::now());
                let failures = poll_all(&state, &config, &devices, &mut addresses).await;
                *state.wiz_status.write().await = poll_status(failures, devices.len()).into();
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
) -> usize {
    let mut failures = 0;
    for device in devices {
        let result = match wiz::client(device, config) {
            Ok(client) => wiz::observe(&client, device).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(observation) => {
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
