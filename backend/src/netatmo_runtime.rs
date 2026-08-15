use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use chrono::Utc;

use crate::{
    AppState, RealtimeEvent,
    config::NetatmoConfig,
    integration_ingest::ingest_observations_with_metadata,
    integrations::netatmo::{self, DeviceSnapshot},
};

pub(crate) async fn netatmo_adapter(state: AppState) {
    let mut previous = None;
    let mut last = None;
    let mut events_initialized = false;
    let mut registered_webhook = None;
    loop {
        let config = state.config.load().netatmo.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            clear(&state, "disabled").await;
            events_initialized = false;
            registered_webhook = None;
        } else if changed
            || last.is_none_or(|value: Instant| {
                value.elapsed()
                    >= Duration::from_secs(config.poll_seconds.min(config.event_poll_seconds))
            })
        {
            if changed {
                events_initialized = false;
            }
            last = Some(Instant::now());
            poll(&state, config, &mut events_initialized).await;
            let current = state.config.load().netatmo.clone();
            if !current.webhook_url.is_empty()
                && registered_webhook.as_ref() != Some(&current.webhook_url)
            {
                match netatmo::Client::new(current.timeout_seconds) {
                    Ok(client) => match client.register_webhook(&current).await {
                        Ok(()) => registered_webhook = Some(current.webhook_url.clone()),
                        Err(error) => {
                            tracing::warn!(%error, "Netatmo webhook registration failed; polling recovery remains active")
                        }
                    },
                    Err(error) => tracing::warn!(%error, "Netatmo webhook client setup failed"),
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, mut config: NetatmoConfig, events_initialized: &mut bool) {
    let client = match netatmo::Client::new(config.timeout_seconds) {
        Ok(client) => client,
        Err(error) => return failed(state, error).await,
    };
    if config.expires_at <= Utc::now().timestamp() + 120 {
        match refresh(state, &client).await {
            Ok(updated) => config = updated,
            Err(error) => return failed(state, error).await,
        }
    }
    let inventory = match client.inventory(&config).await {
        Ok(inventory) => inventory,
        Err(netatmo::Error::Authentication) => match refresh(state, &client).await {
            Ok(updated) => match client.inventory(&updated).await {
                Ok(inventory) => inventory,
                Err(error) => return failed(state, error).await,
            },
            Err(error) => return failed(state, error).await,
        },
        Err(error) => return failed(state, error).await,
    };
    for device in &inventory.devices {
        let values = netatmo::observations(device);
        if !values.is_empty() {
            ingest_observations_with_metadata(
                state,
                &netatmo::address(&device.id),
                &device.name,
                "netatmo",
                None,
                Some("Netatmo".into()),
                device.model.clone(),
                values,
            )
            .await;
        }
    }
    let events = inventory
        .events
        .iter()
        .filter_map(|event| netatmo::camera_event(event, &inventory.devices))
        .collect::<Vec<_>>();
    if !*events_initialized {
        crate::camera_event_runtime::seed_camera_events(state, events).await;
        *events_initialized = true;
    } else {
        for event in events {
            crate::camera_event_runtime::record_camera_event(state, event).await;
        }
    }
    let cameras = inventory
        .devices
        .iter()
        .filter_map(netatmo::camera)
        .collect::<Vec<_>>();
    let changed = *state.netatmo_cameras.read().await != cameras;
    *state.netatmo_cameras.write().await = cameras;
    *state.netatmo_devices.write().await = inventory
        .devices
        .into_iter()
        .map(|device| (device.id.clone(), device))
        .collect();
    *state.netatmo_status.write().await = "connected".into();
    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

pub(crate) async fn refresh(
    state: &AppState,
    client: &netatmo::Client,
) -> Result<NetatmoConfig, netatmo::Error> {
    let _guard = state.config_write_lock.lock().await;
    let current = state.config.load().netatmo.clone();
    let token = client.refresh(&current).await?;
    let mut next = (*state.config.load_full()).clone();
    let expires_at = token.expires_at();
    next.netatmo.access_token = token.access_token;
    if !token.refresh_token.is_empty() {
        next.netatmo.refresh_token = token.refresh_token;
    }
    next.netatmo.expires_at = expires_at;
    let path = crate::integration_settings_api::writable_config_path(state)
        .map_err(|(_, message)| netatmo::Error::Invalid(message))?;
    let saved = crate::integration_settings_api::save_config(next, path)
        .await
        .map_err(|(_, message)| netatmo::Error::Invalid(message))?;
    let result = saved.netatmo.clone();
    state.config.store(std::sync::Arc::new(saved));
    Ok(result)
}

async fn failed(state: &AppState, error: netatmo::Error) {
    tracing::warn!(%error, "Netatmo account update failed; retaining last inventory");
    *state.netatmo_status.write().await = if matches!(error, netatmo::Error::RateLimited) {
        "degraded"
    } else {
        "error"
    }
    .into();
}

async fn clear(state: &AppState, status: &str) {
    *state.netatmo_status.write().await = status.into();
    state.netatmo_devices.write().await.clear();
    if !state.netatmo_cameras.read().await.is_empty() {
        state.netatmo_cameras.write().await.clear();
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

pub(crate) fn devices(state: &AppState) -> &tokio::sync::RwLock<HashMap<String, DeviceSnapshot>> {
    &state.netatmo_devices
}
