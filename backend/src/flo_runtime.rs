use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{
    AppState,
    config::FloConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::flo,
};

const PROTOCOL: &str = "flo";

pub(crate) async fn flo_adapter(state: AppState) {
    let mut previous: Option<FloConfig> = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().flo.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            *state.flo_client.write().await = None;
            clear_discovery(&state).await;
            last_poll = None;
        }
        if !config.enabled {
            *state.flo_status.write().await = "disabled".into();
            if changed {
                state.flo_devices.write().await.clear();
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

async fn poll(state: &AppState, config: &FloConfig) {
    let client = if let Some(client) = state.flo_client.read().await.clone() {
        client
    } else {
        match flo::Client::new(config.timeout_seconds) {
            Ok(client) => {
                *state.flo_client.write().await = Some(client.clone());
                client
            }
            Err(error) => {
                tracing::error!(%error, "could not create Flo client");
                *state.flo_status.write().await = "error".into();
                return;
            }
        }
    };
    match client.devices(config).await {
        Ok(devices) => {
            let mut inventory = HashMap::new();
            for device in devices {
                let address = flo::device_address(&device.id);
                let online = device
                    .raw
                    .get("isConnected")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &device.name,
                    PROTOCOL,
                    None,
                    Some("Flo by Moen".into()),
                    Some(device.model.clone()),
                    flo::observations(&device),
                )
                .await;
                if !online {
                    ingest_availability(state, &address, false, PROTOCOL).await;
                }
                inventory.insert(device.id.clone(), device);
            }
            *state.flo_devices.write().await = inventory;
            *state.flo_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "Flo account update failed; retaining the last sample");
            mark_claimed_devices_unavailable(state).await;
            *state.flo_status.write().await = match error {
                flo::FloError::Authentication => "authentication_required",
                flo::FloError::RateLimited => "rate_limited",
                _ => "error",
            }
            .into();
        }
    }
}

pub(crate) async fn ingest_confirmed_device(state: &AppState, device: &flo::DeviceSnapshot) {
    let address = flo::device_address(&device.id);
    ingest_observations_with_metadata(
        state,
        &address,
        &device.name,
        PROTOCOL,
        None,
        Some("Flo by Moen".into()),
        Some(device.model.clone()),
        flo::observations(device),
    )
    .await;
}

async fn mark_claimed_devices_unavailable(state: &AppState) {
    let addresses = {
        let home = state.home.read().await;
        home.devices()
            .filter(|device| device.metadata.protocol.as_deref() == Some(PROTOCOL))
            .filter_map(|device| device.metadata.address.clone())
            .collect::<Vec<_>>()
    };
    for address in addresses {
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_identity_is_stable() {
        assert_eq!(flo::device_address("98765"), "flo:98765");
    }
}
