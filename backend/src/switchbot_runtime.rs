use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{
    AppState,
    config::SwitchBotConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::switchbot,
};

const PROTOCOL: &str = "switchbot";

pub(crate) async fn switchbot_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().switchbot.clone();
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

async fn poll(state: &AppState, config: &SwitchBotConfig) {
    let client = match switchbot::Client::new(config.timeout_seconds) {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create SwitchBot client");
            *state.switchbot_status.write().await = "error".into();
            return;
        }
    };
    match client.devices(config).await {
        Ok(devices) => {
            let mut inventory = HashMap::new();
            for device in devices {
                let address = switchbot::device_address(&device.id);
                let online = device.online;
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &device.name,
                    PROTOCOL,
                    None,
                    Some("SwitchBot".into()),
                    Some(device.device_type.clone()),
                    switchbot::observations(&device),
                )
                .await;
                if !online {
                    ingest_availability(state, &address, false, PROTOCOL).await;
                }
                inventory.insert(device.id.clone(), device);
            }
            *state.switchbot_devices.write().await = inventory;
            *state.switchbot_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "SwitchBot account update failed; retaining the last sample");
            mark_claimed_devices_unavailable(state).await;
            *state.switchbot_status.write().await = match error {
                switchbot::SwitchBotError::Authentication => "authentication_required",
                switchbot::SwitchBotError::RateLimited => "rate_limited",
                _ => "error",
            }
            .into();
        }
    }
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

async fn disable(state: &AppState, changed: bool) {
    *state.switchbot_status.write().await = "disabled".into();
    if changed {
        state.switchbot_devices.write().await.clear();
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
        assert_eq!(switchbot::device_address("ABC123"), "switchbot:ABC123");
        assert_eq!(PROTOCOL, "switchbot");
    }
}
