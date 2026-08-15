use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use chrono::Utc;

use crate::{
    AppState, RealtimeEvent,
    config::RingConfig,
    domain::{CameraChannel, CameraDevice, CameraRecordingMode, CapabilityKind, CapabilityValue},
    integration_ingest::ingest_observations_with_metadata,
    integrations::ring,
};

pub(crate) async fn ring_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    let mut events_initialized = false;
    loop {
        let config = state.config.load().ring.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            clear(&state, "disabled").await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, config, &mut events_initialized).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, mut config: RingConfig, events_initialized: &mut bool) {
    let client = match ring::Client::new(config.timeout_seconds) {
        Ok(client) => client,
        Err(_) => {
            *state.ring_status.write().await = "error".into();
            return;
        }
    };
    if config.expires_at <= Utc::now().timestamp() + 120 {
        match refresh(state, &client).await {
            Ok(updated) => config = updated,
            Err(error) => {
                tracing::warn!(%error, "Ring token refresh failed");
                *state.ring_status.write().await = "error".into();
                return;
            }
        }
    }
    let devices = match client.devices(&config).await {
        Ok(devices) => devices,
        Err(ring::RingError::Authentication) => match refresh(state, &client).await {
            Ok(updated) => match client.devices(&updated).await {
                Ok(devices) => devices,
                Err(error) => return poll_error(state, error).await,
            },
            Err(error) => return poll_error(state, error).await,
        },
        Err(error) => return poll_error(state, error).await,
    };
    for device in &devices {
        ingest_observations_with_metadata(
            state,
            &ring::device_address(&device.id),
            &device.name,
            "ring",
            None,
            Some("Ring".into()),
            Some(device.model.clone()),
            ring::observations(device),
        )
        .await;
    }
    match client.events(&config, &devices).await {
        Ok(events) if !*events_initialized => {
            crate::camera_event_runtime::seed_camera_events(state, events).await;
            *events_initialized = true;
        }
        Ok(events) => {
            for event in events {
                crate::camera_event_runtime::record_camera_event(state, event).await;
            }
        }
        Err(error) => {
            tracing::warn!(%error, "Ring event history update failed; retaining prior events");
        }
    }
    let cameras = devices
        .iter()
        .filter(|device| device.camera)
        .map(camera)
        .collect::<Vec<_>>();
    let cameras_changed = *state.ring_cameras.read().await != cameras;
    *state.ring_cameras.write().await = cameras;
    *state.ring_devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (device.id.clone(), device))
        .collect::<HashMap<_, _>>();
    *state.ring_status.write().await = if devices.is_empty() {
        "unconfigured"
    } else {
        "connected"
    }
    .into();
    if cameras_changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

async fn refresh(state: &AppState, client: &ring::Client) -> Result<RingConfig, ring::RingError> {
    let _guard = state.config_write_lock.lock().await;
    let current = state.config.load().ring.clone();
    let token = client.refresh(&current).await?;
    let mut next = (*state.config.load_full()).clone();
    next.ring.access_token = token.access_token;
    next.ring.refresh_token = token.refresh_token;
    next.ring.expires_at = token.expires_at;
    let path = crate::integration_settings_api::writable_config_path(state)
        .map_err(|(_, message)| ring::RingError::InvalidResponse(message))?;
    let saved = crate::integration_settings_api::save_config(next, path)
        .await
        .map_err(|(_, message)| ring::RingError::InvalidResponse(message))?;
    let config = saved.ring.clone();
    state.config.store(std::sync::Arc::new(saved));
    Ok(config)
}

async fn poll_error(state: &AppState, error: ring::RingError) {
    tracing::warn!(%error, "Ring account update failed; retaining the last inventory");
    *state.ring_status.write().await = match error {
        ring::RingError::RateLimited => "degraded",
        _ => "error",
    }
    .into();
}

fn camera(device: &ring::DeviceSnapshot) -> CameraDevice {
    let motion = device.observations.iter().any(|item| {
        item.kind == CapabilityKind::Motion && item.value == CapabilityValue::Boolean(true)
    });
    CameraDevice {
        id: ring::camera_address(&device.id),
        name: device.name.clone(),
        model: device.model.clone(),
        integration: "ring".into(),
        live_stream_url: None,
        online: device.online,
        recording: device.has_recordings,
        recording_mode: if device.has_recordings {
            CameraRecordingMode::Detections
        } else {
            CameraRecordingMode::Never
        },
        motion_detection: motion,
        firmware: device.firmware.clone(),
        ip_address: None,
        network_client_id: None,
        connected_to: Some("Ring cloud API".into()),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: device.has_speaker,
        microphone_enabled: true,
        last_seen: device.online.then(Utc::now),
        channels: vec![CameraChannel {
            id: 0,
            name: "Snapshot".into(),
            width: 1920,
            height: 1080,
            fps: 1,
        }],
    }
}

async fn clear(state: &AppState, status: &str) {
    *state.ring_status.write().await = status.into();
    state.ring_devices.write().await.clear();
    if !state.ring_cameras.read().await.is_empty() {
        state.ring_cameras.write().await.clear();
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}
