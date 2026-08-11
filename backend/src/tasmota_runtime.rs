use crate::{
    AppState,
    config::TasmotaConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::tasmota,
};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;

pub(crate) async fn tasmota_adapter(state: AppState) {
    let mut previous = None;
    let mut addresses = HashMap::<String, HashSet<String>>::new();
    let mut last_poll = None;
    loop {
        let config = state.config.load().tasmota.clone();
        let changed = previous.as_ref() != Some(&config);
        if changed {
            reconcile(&state, &config, &mut addresses).await;
            previous = Some(config.clone());
            last_poll = None;
        }
        if !config.enabled {
            *state.tasmota_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.tasmota_status.write().await = "unconfigured".into();
        } else if last_poll
            .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_all(&state, &config, &mut addresses).await;
            *state.tasmota_status.write().await =
                poll_status(failures, config.devices.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn reconcile(
    state: &AppState,
    config: &TasmotaConfig,
    addresses: &mut HashMap<String, HashSet<String>>,
) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    addresses.retain(|id, _| configured.contains(id));
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "tasmota"
            || tasmota::parse_address(&discovery.address)
                .is_ok_and(|(id, _)| configured.contains(id))
    });
}

async fn poll_all(
    state: &AppState,
    config: &TasmotaConfig,
    addresses: &mut HashMap<String, HashSet<String>>,
) -> usize {
    let mut failures = 0;
    for device in &config.devices {
        let result = async {
            let client = tasmota::client(device, config)?;
            tasmota::observe(&client, device).await
        }
        .await;
        match result {
            Ok(observation) => {
                let current = observation
                    .batches
                    .iter()
                    .map(|batch| batch.address.clone())
                    .collect::<HashSet<_>>();
                if let Some(previous) = addresses.get(&device.id) {
                    for removed in previous.difference(&current) {
                        ingest_availability(state, removed, false, "tasmota").await;
                    }
                }
                for batch in observation.batches {
                    ingest_observations_with_metadata(
                        state,
                        &batch.address,
                        &batch.name,
                        "tasmota",
                        None,
                        Some("Tasmota".into()),
                        observation.model.clone(),
                        batch.observations,
                    )
                    .await;
                }
                addresses.insert(device.id.clone(), current);
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.id, %error, "Tasmota poll failed");
                if let Some(known) = addresses.get(&device.id) {
                    for address in known {
                        ingest_availability(state, address, false, "tasmota").await;
                    }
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
    fn status_tracks_partial_outages() {
        assert_eq!(poll_status(0, 2), "connected");
        assert_eq!(poll_status(1, 2), "degraded");
        assert_eq!(poll_status(2, 2), "error");
    }
}
