use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{
    AppState,
    config::TahomaConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::tahoma,
};

const PROTOCOL: &str = "tahoma";

pub(crate) async fn tahoma_adapter(state: AppState) {
    let mut previous: Option<TahomaConfig> = None;
    let mut client: Option<tahoma::Client> = None;
    let mut listener_id: Option<String> = None;
    let mut last_setup: Option<Instant> = None;
    loop {
        let config = state.config.load().tahoma.clone();
        let changed = previous.as_ref() != Some(&config);
        if changed {
            unregister(&client, listener_id.take()).await;
            client = None;
            last_setup = None;
            clear_discovery(&state).await;
        }
        previous = Some(config.clone());
        if !config.enabled {
            *state.tahoma_status.write().await = "disabled".into();
            if changed {
                state.tahoma_devices.write().await.clear();
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        if client.is_none() {
            match tahoma::Client::new(&config) {
                Ok(value) => client = Some(value),
                Err(error) => {
                    tracing::error!(%error, "could not create TaHoma client");
                    *state.tahoma_status.write().await = "error".into();
                }
            }
        }
        let Some(active) = client.as_ref() else {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        };
        if listener_id.is_none() {
            match active.register_events().await {
                Ok(value) => listener_id = Some(value),
                Err(error) => set_error(&state, &error).await,
            }
        }
        let recovery_due = last_setup
            .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds));
        let event_due = if let Some(id) = listener_id.as_deref() {
            match active.fetch_events(id).await {
                Ok(events) => !events.is_empty(),
                Err(tahoma::TahomaError::ListenerExpired) => {
                    listener_id = None;
                    true
                }
                Err(error) => {
                    set_error(&state, &error).await;
                    false
                }
            }
        } else {
            false
        };
        if recovery_due || event_due {
            last_setup = Some(Instant::now());
            refresh(&state, active).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn refresh(state: &AppState, client: &tahoma::Client) {
    match client.setup().await {
        Ok(devices) => {
            let mut inventory = HashMap::new();
            for device in devices.into_iter().filter(tahoma::mapping_supported) {
                let address = tahoma::device_address(&device.device_url);
                let online = device.available && device.enabled;
                let name = if device.label.trim().is_empty() {
                    &device.definition.widget_name
                } else {
                    &device.label
                };
                ingest_observations_with_metadata(
                    state,
                    &address,
                    name,
                    PROTOCOL,
                    None,
                    Some("Somfy".into()),
                    Some(device.definition.widget_name.clone()),
                    tahoma::observations(&device),
                )
                .await;
                if !online {
                    ingest_availability(state, &address, false, PROTOCOL).await;
                }
                inventory.insert(device.device_url.clone(), device);
            }
            *state.tahoma_devices.write().await = inventory;
            *state.tahoma_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "TaHoma setup refresh failed; retaining the last sample");
            mark_claimed_devices_unavailable(state).await;
            set_error(state, &error).await;
        }
    }
}

async fn unregister(client: &Option<tahoma::Client>, listener_id: Option<String>) {
    if let (Some(client), Some(listener_id)) = (client, listener_id)
        && let Err(error) = client.unregister_events(&listener_id).await
    {
        tracing::debug!(%error, "could not unregister previous TaHoma event listener");
    }
}

async fn set_error(state: &AppState, error: &tahoma::TahomaError) {
    *state.tahoma_status.write().await = match error {
        tahoma::TahomaError::Authentication => "authentication_required",
        tahoma::TahomaError::RateLimited => "rate_limited",
        _ => "error",
    }
    .into();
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
    fn provider_identity_preserves_the_gateway_device_url() {
        assert_eq!(
            tahoma::device_address("io://1234/5678"),
            "tahoma:io://1234/5678"
        );
    }
}
