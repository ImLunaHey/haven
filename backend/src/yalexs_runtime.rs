use crate::{
    AppState, CameraChannel, CameraDevice, CameraRecordingMode, CapabilityKind, CapabilityValue,
    RealtimeEvent,
    config::YaleXsConfig,
    integration_ingest::ingest_observations_with_metadata,
    integrations::yalexs::{self, Brand, DeviceSnapshot},
};
use chrono::Utc;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
pub(crate) async fn august_adapter(state: AppState) {
    adapter(state, Brand::August).await
}
pub(crate) async fn yale_adapter(state: AppState) {
    adapter(state, Brand::Yale).await
}
async fn adapter(state: AppState, brand: Brand) {
    let mut previous = None;
    let mut last = None;
    let mut events_initialized = false;
    loop {
        let config = match brand {
            Brand::August => state.config.load().august.clone(),
            Brand::Yale => state.config.load().yale.clone(),
        };
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            clear(&state, brand, "disabled").await;
            events_initialized = false;
        } else if changed
            || last.is_none_or(|v: Instant| v.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last = Some(Instant::now());
            if changed {
                events_initialized = false;
            }
            poll(&state, brand, config, &mut events_initialized).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
async fn poll(
    state: &AppState,
    brand: Brand,
    mut config: YaleXsConfig,
    events_initialized: &mut bool,
) {
    let client = match yalexs::Client::new(brand, config.timeout_seconds) {
        Ok(v) => v,
        Err(e) => return failed(state, brand, e).await,
    };
    if config.expires_at <= Utc::now().timestamp() + 120 {
        match refresh(state, brand, &client).await {
            Ok(v) => config = v,
            Err(e) => return failed(state, brand, e).await,
        }
    }
    match client.devices(&config).await {
        Ok(devices) => {
            for device in &devices {
                let observations = yalexs::observations(device);
                if !observations.is_empty() {
                    ingest_observations_with_metadata(
                        state,
                        &yalexs::address(brand, &device.id),
                        &device.name,
                        brand.id(),
                        None,
                        Some(if brand == Brand::August {
                            "August".into()
                        } else {
                            "Yale".into()
                        }),
                        device.model.clone(),
                        observations,
                    )
                    .await;
                }
            }
            let map = devices
                .iter()
                .cloned()
                .map(|v| (v.id.clone(), v))
                .collect::<HashMap<_, _>>();
            match client.activities(&config).await {
                Ok(activities) => {
                    let events = activities
                        .iter()
                        .filter_map(|activity| yalexs::activity_event(brand, activity, &map))
                        .collect::<Vec<_>>();
                    if !*events_initialized {
                        crate::camera_event_runtime::seed_camera_events(state, events).await;
                        *events_initialized = true;
                    } else {
                        for event in events {
                            crate::camera_event_runtime::record_camera_event(state, event).await;
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, provider = brand.id(), "access activity history update failed; retaining earlier events");
                }
            }
            let cameras = devices
                .iter()
                .filter(|device| device.family == yalexs::Family::Doorbell)
                .map(|device| camera(brand, device))
                .collect::<Vec<_>>();
            match brand {
                Brand::August => {
                    let changed = *state.august_cameras.read().await != cameras;
                    *state.august_cameras.write().await = cameras;
                    *state.august_devices.write().await = map;
                    *state.august_status.write().await = "connected".into();
                    if changed {
                        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
                    }
                }
                Brand::Yale => {
                    let changed = *state.yale_cameras.read().await != cameras;
                    *state.yale_cameras.write().await = cameras;
                    *state.yale_devices.write().await = map;
                    *state.yale_status.write().await = "connected".into();
                    if changed {
                        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
                    }
                }
            }
        }
        Err(e) => failed(state, brand, e).await,
    }
}
pub(crate) async fn refresh(
    state: &AppState,
    brand: Brand,
    client: &yalexs::Client,
) -> Result<YaleXsConfig, yalexs::Error> {
    let _guard = state.config_write_lock.lock().await;
    let current = match brand {
        Brand::August => state.config.load().august.clone(),
        Brand::Yale => state.config.load().yale.clone(),
    };
    let token = client.refresh(&current).await?;
    let expires = token.expires_at();
    let mut next = (*state.config.load_full()).clone();
    let target = match brand {
        Brand::August => &mut next.august,
        Brand::Yale => &mut next.yale,
    };
    target.access_token = token.access_token;
    if !token.refresh_token.is_empty() {
        target.refresh_token = token.refresh_token;
    }
    target.expires_at = expires;
    let path = crate::integration_settings_api::writable_config_path(state)
        .map_err(|(_, m)| yalexs::Error::Invalid(m))?;
    let saved = crate::integration_settings_api::save_config(next, path)
        .await
        .map_err(|(_, m)| yalexs::Error::Invalid(m))?;
    let result = match brand {
        Brand::August => saved.august.clone(),
        Brand::Yale => saved.yale.clone(),
    };
    state.config.store(std::sync::Arc::new(saved));
    Ok(result)
}
async fn failed(state: &AppState, brand: Brand, error: yalexs::Error) {
    tracing::warn!(%error,provider=brand.id(),"access account update failed");
    let status = if matches!(error, yalexs::Error::RateLimited) {
        "degraded"
    } else {
        "error"
    };
    match brand {
        Brand::August => *state.august_status.write().await = status.into(),
        Brand::Yale => *state.yale_status.write().await = status.into(),
    }
}
async fn clear(state: &AppState, brand: Brand, status: &str) {
    match brand {
        Brand::August => {
            *state.august_status.write().await = status.into();
            state.august_devices.write().await.clear();
            if !state.august_cameras.read().await.is_empty() {
                state.august_cameras.write().await.clear();
                let _ = state.tx.send(RealtimeEvent::CamerasChanged);
            }
        }
        Brand::Yale => {
            *state.yale_status.write().await = status.into();
            state.yale_devices.write().await.clear();
            if !state.yale_cameras.read().await.is_empty() {
                state.yale_cameras.write().await.clear();
                let _ = state.tx.send(RealtimeEvent::CamerasChanged);
            }
        }
    }
}

fn camera(brand: Brand, device: &DeviceSnapshot) -> CameraDevice {
    let online = yalexs::observations(device).iter().any(|observation| {
        observation.kind == CapabilityKind::Connectivity
            && observation.value == CapabilityValue::Boolean(true)
    });
    CameraDevice {
        id: yalexs::address(brand, &device.id),
        name: device.name.clone(),
        model: device.model.clone().unwrap_or_else(|| "Doorbell".into()),
        integration: brand.id().into(),
        live_stream_url: None,
        online,
        recording: false,
        recording_mode: CameraRecordingMode::Never,
        motion_detection: false,
        firmware: None,
        ip_address: None,
        network_client_id: None,
        connected_to: Some(format!("{} cloud API", brand.id())),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: false,
        microphone_enabled: false,
        last_seen: online.then(Utc::now),
        channels: vec![CameraChannel {
            id: 0,
            name: "Snapshot".into(),
            width: 1280,
            height: 720,
            fps: 1,
        }],
    }
}
pub(crate) fn devices(
    state: &AppState,
    brand: Brand,
) -> &tokio::sync::RwLock<HashMap<String, DeviceSnapshot>> {
    match brand {
        Brand::August => &state.august_devices,
        Brand::Yale => &state.yale_devices,
    }
}
