use std::time::{Duration, Instant};

use crate::{
    AppState,
    config::SmartThingsConfig,
    integration_ingest::{ingest_availability, ingest_provider_observations_with_metadata},
    integrations::smartthings,
};

const PROTOCOL: &str = "smartthings";

pub(crate) async fn smartthings_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().smartthings.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            if changed {
                clear_discovery(&state).await;
            }
            last_poll = Some(Instant::now());
            poll(&state, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, config: &SmartThingsConfig) {
    let client = match smartthings::Client::new(&config.access_token, config.timeout_seconds) {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create SmartThings client");
            *state.smartthings_status.write().await = "error".into();
            return;
        }
    };
    match client.devices().await {
        Ok(batch) => {
            if let Some(warning) = &batch.placement_warning {
                tracing::warn!(%warning, "SmartThings placement metadata is temporarily unavailable");
            }
            for snapshot in batch.devices {
                let address = smartthings::device_address(&snapshot.device.device_id);
                let name = snapshot
                    .device
                    .label
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(&snapshot.device.name)
                    .to_owned();
                let online = snapshot.online;
                let previous = provider_metadata(state, &address).await;
                let provider = smartthings::provider_metadata(&snapshot, previous.as_ref());
                ingest_provider_observations_with_metadata(
                    state,
                    &address,
                    &name,
                    PROTOCOL,
                    snapshot.device.manufacturer_name.clone(),
                    snapshot.device.presentation_id.clone(),
                    provider,
                    smartthings::observations(&snapshot),
                )
                .await;
                if !online {
                    ingest_availability(state, &address, false, PROTOCOL).await;
                }
            }
            *state.smartthings_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "SmartThings account update failed; retaining the last sample");
            mark_claimed_devices_unavailable(state).await;
            *state.smartthings_status.write().await = match error {
                smartthings::SmartThingsError::Authentication => "authentication_required",
                smartthings::SmartThingsError::Forbidden => "permission_required",
                smartthings::SmartThingsError::RateLimited => "rate_limited",
                _ => "error",
            }
            .into();
        }
    }
}

async fn provider_metadata(
    state: &AppState,
    address: &str,
) -> Option<crate::domain::ProviderDeviceMetadata> {
    let claimed = {
        let home = state.home.read().await;
        home.devices()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .and_then(|device| device.metadata.provider.clone())
    };
    if claimed.is_some() {
        return claimed;
    }
    state
        .discoveries
        .read()
        .await
        .iter()
        .find(|device| device.address == address)
        .and_then(|device| device.provider.clone())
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

async fn disable(state: &AppState, config_changed: bool) {
    *state.smartthings_status.write().await = "disabled".into();
    if config_changed {
        clear_discovery(state).await;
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
    fn provider_identity_is_native_and_stable() {
        assert_eq!(
            smartthings::device_address("device-uuid"),
            "smartthings:device-uuid"
        );
        assert_eq!(PROTOCOL, "smartthings");
    }
}
