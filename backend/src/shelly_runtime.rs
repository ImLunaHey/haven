use crate::{
    AppState,
    config::{ShellyConfig, ShellyDeviceConfig},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::shelly::{self, ShellyClient},
};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;

struct RuntimeDevice {
    config: ShellyDeviceConfig,
    client: ShellyClient,
    addresses: HashSet<String>,
}

pub(crate) async fn shelly_adapter(state: AppState) {
    let mut previous = None;
    let mut devices = HashMap::<String, RuntimeDevice>::new();
    let mut last_poll = None;
    loop {
        let config = state.config.load().shelly.clone();
        let changed = previous.as_ref() != Some(&config);
        if changed {
            reconcile(&state, &config, &mut devices).await;
            previous = Some(config.clone());
            last_poll = None;
        }
        if !config.enabled {
            *state.shelly_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.shelly_status.write().await = "unconfigured".into();
        } else if last_poll
            .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_all(&state, &mut devices).await;
            *state.shelly_status.write().await = poll_status(failures, devices.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn reconcile(
    state: &AppState,
    config: &ShellyConfig,
    devices: &mut HashMap<String, RuntimeDevice>,
) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    devices.retain(|id, _| configured.contains(id));
    for device in &config.devices {
        let unchanged = devices
            .get(&device.id)
            .is_some_and(|runtime| runtime.config == *device);
        if unchanged {
            continue;
        }
        match ShellyClient::new(device, config) {
            Ok(client) => {
                devices.insert(
                    device.id.clone(),
                    RuntimeDevice {
                        config: device.clone(),
                        client,
                        addresses: HashSet::new(),
                    },
                );
            }
            Err(error) => {
                tracing::warn!(device = %device.id, %error, "could not configure Shelly client")
            }
        }
    }
    state.discoveries.write().await.retain(|discovery| {
        if discovery.protocol != "shelly" {
            return true;
        }
        shelly::parse_address(&discovery.address).is_ok_and(|(id, _)| configured.contains(id))
    });
}

async fn poll_all(state: &AppState, devices: &mut HashMap<String, RuntimeDevice>) -> usize {
    let mut failures = 0;
    for device in devices.values_mut() {
        match shelly::observe(&device.client, &device.config).await {
            Ok((info, batches)) => {
                let current = batches
                    .iter()
                    .map(|batch| batch.address.clone())
                    .collect::<HashSet<_>>();
                for removed in device.addresses.difference(&current) {
                    ingest_availability(state, removed, false, "shelly").await;
                }
                for batch in batches {
                    ingest_observations_with_metadata(
                        state,
                        &batch.address,
                        &batch.name,
                        "shelly",
                        None,
                        Some("Shelly".into()),
                        Some(info.model.clone()),
                        batch.observations,
                    )
                    .await;
                }
                device.addresses = current;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.config.id, %error, "Shelly poll failed");
                for address in &device.addresses {
                    ingest_availability(state, address, false, "shelly").await;
                }
            }
        }
    }
    failures
}

fn poll_status(failures: usize, total: usize) -> &'static str {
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
    fn status_distinguishes_complete_and_partial_outages() {
        assert_eq!(poll_status(0, 3), "connected");
        assert_eq!(poll_status(1, 3), "degraded");
        assert_eq!(poll_status(3, 3), "error");
    }
}
