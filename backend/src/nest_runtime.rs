use std::{collections::HashMap, time::Duration};

use chrono::Utc;

use crate::{
    AppState, RealtimeEvent, config::NestConfig,
    integration_ingest::ingest_observations_with_metadata, integrations::nest,
};

pub(crate) async fn nest_adapter(state: AppState) {
    let mut previous = None;
    let mut poll = tokio::time::interval(Duration::from_secs(1));
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut last_devices = None;
    let mut last_events = None;
    let mut events_initialized = false;
    loop {
        poll.tick().await;
        let config = state.config.load().nest.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            clear(&state, "disabled").await;
            last_devices = None;
            last_events = None;
            events_initialized = false;
            continue;
        }
        let client = match nest::Client::new(config.timeout_seconds) {
            Ok(client) => client,
            Err(error) => {
                tracing::warn!(%error, "Nest client setup failed");
                *state.nest_status.write().await = "error".into();
                continue;
            }
        };
        let config = match ready_config(&state, &client, config).await {
            Ok(config) => config,
            Err(error) => {
                poll_error(&state, error).await;
                continue;
            }
        };
        if changed || elapsed(last_devices, config.poll_seconds) {
            match refresh_devices(&state, &client, &config).await {
                Ok(()) => last_devices = Some(std::time::Instant::now()),
                Err(error) => poll_error(&state, error).await,
            }
        }
        if !config.subscription_name.is_empty()
            && (changed || elapsed(last_events, config.event_poll_seconds))
        {
            match pull_events(&state, &client, &config, &mut events_initialized).await {
                Ok(resource_changed) => {
                    last_events = Some(std::time::Instant::now());
                    if resource_changed {
                        match refresh_devices(&state, &client, &config).await {
                            Ok(()) => last_devices = Some(std::time::Instant::now()),
                            Err(error) => poll_error(&state, error).await,
                        }
                    }
                }
                Err(error) => poll_error(&state, error).await,
            }
        }
    }
}

fn elapsed(last: Option<std::time::Instant>, seconds: u64) -> bool {
    last.is_none_or(|instant| instant.elapsed() >= Duration::from_secs(seconds))
}

async fn ready_config(
    state: &AppState,
    client: &nest::Client,
    config: NestConfig,
) -> Result<NestConfig, nest::NestError> {
    if config.expires_at <= Utc::now().timestamp() + 120 {
        refresh_token(state, client).await
    } else {
        Ok(config)
    }
}

async fn refresh_devices(
    state: &AppState,
    client: &nest::Client,
    config: &NestConfig,
) -> Result<(), nest::NestError> {
    let devices = client.devices(config).await?;
    for device in &devices {
        let observations = nest::observations(device);
        if observations.is_empty() {
            continue;
        }
        ingest_observations_with_metadata(
            state,
            &nest::device_address(device.id()),
            &device.display_name(),
            "nest",
            None,
            Some("Google Nest".into()),
            Some(
                device
                    .device_type
                    .rsplit('.')
                    .next()
                    .unwrap_or("Nest device")
                    .into(),
            ),
            observations,
        )
        .await;
    }
    let cameras = devices.iter().filter_map(nest::camera).collect::<Vec<_>>();
    let cameras_changed = *state.nest_cameras.read().await != cameras;
    *state.nest_cameras.write().await = cameras;
    *state.nest_devices.write().await = devices
        .into_iter()
        .map(|device| (device.id().to_owned(), device))
        .collect::<HashMap<_, _>>();
    *state.nest_status.write().await = "connected".into();
    if cameras_changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
    Ok(())
}

async fn pull_events(
    state: &AppState,
    client: &nest::Client,
    config: &NestConfig,
    initialized: &mut bool,
) -> Result<bool, nest::NestError> {
    let batch = client.pull_events(config).await?;
    let devices = state
        .nest_devices
        .read()
        .await
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let events = nest::camera_events(&batch.payloads, &devices);
    if !*initialized {
        crate::camera_event_runtime::seed_camera_events(state, events).await;
        *initialized = true;
    } else {
        for event in events {
            crate::camera_event_runtime::record_camera_event(state, event).await;
        }
    }
    client
        .acknowledge(config, &batch.acknowledgement_ids)
        .await?;
    Ok(batch.payloads.iter().any(|payload| {
        payload
            .pointer("/resourceUpdate/traits")
            .is_some_and(|traits| !traits.is_null())
    }))
}

pub(crate) async fn refresh_token(
    state: &AppState,
    client: &nest::Client,
) -> Result<NestConfig, nest::NestError> {
    let _guard = state.config_write_lock.lock().await;
    let current = state.config.load().nest.clone();
    let token = client.refresh(&current).await?;
    let mut next = (*state.config.load_full()).clone();
    let expires_at = token.expires_at();
    next.nest.access_token = token.access_token;
    if !token.refresh_token.is_empty() {
        next.nest.refresh_token = token.refresh_token;
    }
    next.nest.expires_at = expires_at;
    let path = crate::integration_settings_api::writable_config_path(state)
        .map_err(|(_, message)| nest::NestError::InvalidResponse(message))?;
    let saved = crate::integration_settings_api::save_config(next, path)
        .await
        .map_err(|(_, message)| nest::NestError::InvalidResponse(message))?;
    let config = saved.nest.clone();
    state.config.store(std::sync::Arc::new(saved));
    Ok(config)
}

async fn poll_error(state: &AppState, error: nest::NestError) {
    tracing::warn!(%error, "Nest update failed; retaining last confirmed state");
    *state.nest_status.write().await = match error {
        nest::NestError::RateLimited => "degraded",
        _ => "error",
    }
    .into();
}

async fn clear(state: &AppState, status: &str) {
    *state.nest_status.write().await = status.into();
    state.nest_devices.write().await.clear();
    if !state.nest_cameras.read().await.is_empty() {
        state.nest_cameras.write().await.clear();
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}
