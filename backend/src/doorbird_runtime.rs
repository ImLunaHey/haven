use std::{
    collections::HashMap,
    net::IpAddr,
    time::{Duration, Instant},
};

use chrono::Utc;
use futures::StreamExt;
use tokio::task::JoinHandle;

use crate::{
    AppState,
    camera_event_runtime::record_camera_event,
    config::{DoorBirdConfig, DoorBirdDeviceConfig},
    domain::{
        CameraChannel, CameraDevice, CameraEvent, CameraEventKind, CameraRecordingMode,
        DeviceControlPolicy, RealtimeEvent,
    },
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::doorbird,
};

const PROTOCOL: &str = "doorbird";

pub(crate) async fn doorbird_adapter(state: AppState) {
    let mut previous: Option<DoorBirdConfig> = None;
    let mut last_poll: Option<Instant> = None;
    let mut monitors: Vec<JoinHandle<()>> = vec![];
    loop {
        let config = state.config.load().doorbird.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            for task in monitors.drain(..) {
                task.abort();
            }
            state.doorbird_devices.write().await.clear();
            state.doorbird_cameras.write().await.clear();
            clear_discovery(&state).await;
            last_poll = None;
            if config.enabled {
                monitors = config
                    .devices
                    .iter()
                    .cloned()
                    .map(|device| {
                        tokio::spawn(monitor_device(
                            state.clone(),
                            device,
                            config.timeout_seconds,
                        ))
                    })
                    .collect();
            }
        }
        if !config.enabled {
            *state.doorbird_status.write().await = "disabled".into();
        } else if last_poll
            .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, config: &DoorBirdConfig) {
    let mut inventory = HashMap::new();
    let mut cameras = Vec::new();
    let mut authentication_failed = false;
    for target in &config.devices {
        let client = match doorbird::Client::new(target, config.timeout_seconds) {
            Ok(client) => client,
            Err(error) => {
                tracing::warn!(%error, device = %target.id, "could not create DoorBird client");
                continue;
            }
        };
        match client.info(&target.id, &target.name).await {
            Ok(device) => {
                publish(state, &device, false, false).await;
                cameras.push(camera(&device));
                inventory.insert(device.identity.clone(), device);
            }
            Err(error) => {
                tracing::warn!(%error, device = %target.id, "DoorBird information refresh failed");
                authentication_failed |= matches!(error, doorbird::DoorBirdError::Authentication);
                if let Some(mut device) = state
                    .doorbird_devices
                    .read()
                    .await
                    .values()
                    .find(|device| device.config_id == target.id)
                    .cloned()
                {
                    device.online = false;
                    ingest_availability(
                        state,
                        &doorbird::device_address(&device.identity),
                        false,
                        PROTOCOL,
                    )
                    .await;
                    cameras.push(camera(&device));
                    inventory.insert(device.identity.clone(), device);
                }
            }
        }
    }
    let online = inventory.values().filter(|device| device.online).count();
    *state.doorbird_devices.write().await = inventory;
    *state.doorbird_cameras.write().await = cameras;
    *state.doorbird_status.write().await = if authentication_failed {
        "authentication_required"
    } else if online > 0 {
        "connected"
    } else {
        "error"
    }
    .into();
    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
}

async fn monitor_device(state: AppState, config: DoorBirdDeviceConfig, timeout_seconds: u64) {
    let Ok(client) = doorbird::Client::new(&config, timeout_seconds) else {
        return;
    };
    let mut delay = 1;
    loop {
        match client.monitor().await {
            Ok(response) => {
                delay = 1;
                if let Err(error) = consume_monitor(&state, &config.id, response).await {
                    tracing::debug!(%error, device = %config.id, "DoorBird event monitor reconnecting");
                }
            }
            Err(error) => {
                tracing::debug!(%error, device = %config.id, "DoorBird event monitor unavailable")
            }
        }
        tokio::time::sleep(Duration::from_secs(delay)).await;
        delay = (delay * 2).min(30);
    }
}

async fn consume_monitor(
    state: &AppState,
    config_id: &str,
    response: reqwest::Response,
) -> Result<(), doorbird::DoorBirdError> {
    let mut stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut doorbell = false;
    let mut motion = false;
    while let Some(chunk) = stream.next().await {
        buffer.push_str(&String::from_utf8_lossy(&chunk?));
        for update in monitor_updates(&mut buffer) {
            let (changed, is_high) = match update.kind {
                MonitorKind::Doorbell => {
                    let changed = doorbell != update.high;
                    doorbell = update.high;
                    (changed, doorbell)
                }
                MonitorKind::Motion => {
                    let changed = motion != update.high;
                    motion = update.high;
                    (changed, motion)
                }
            };
            if !changed {
                continue;
            }
            let device = state
                .doorbird_devices
                .read()
                .await
                .values()
                .find(|device| device.config_id == config_id)
                .cloned();
            if let Some(device) = device {
                publish(state, &device, doorbell, motion).await;
                update_camera_motion(state, &device.identity, motion).await;
                if is_high {
                    record_event(state, &device, update.kind).await;
                }
            }
        }
    }
    Ok(())
}

async fn publish(
    state: &AppState,
    device: &doorbird::DeviceSnapshot,
    doorbell: bool,
    motion: bool,
) {
    let address = doorbird::device_address(&device.identity);
    ingest_observations_with_metadata(
        state,
        &address,
        &device.name,
        PROTOCOL,
        None,
        Some("DoorBird".into()),
        Some(device.model.clone()),
        doorbird::observations(device, doorbell, motion),
    )
    .await;
    enforce_protected_control(state, &address).await;
}

async fn enforce_protected_control(state: &AppState, address: &str) {
    let changed = {
        let mut home = state.home.write().await;
        home.devices_mut()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .is_some_and(|device| {
                if device.metadata.control_policy == Some(DeviceControlPolicy::MonitorOnly)
                    || device.metadata.control_policy == Some(DeviceControlPolicy::Protected)
                {
                    false
                } else {
                    device.metadata.control_policy = Some(DeviceControlPolicy::Protected);
                    true
                }
            })
    };
    if changed {
        let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    }
}

async fn update_camera_motion(state: &AppState, identity: &str, motion: bool) {
    if let Some(camera) = state
        .doorbird_cameras
        .write()
        .await
        .iter_mut()
        .find(|camera| camera.id == doorbird::camera_id(identity))
    {
        camera.motion_detection = motion;
        camera.last_seen = Some(Utc::now());
    }
    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
}

async fn record_event(state: &AppState, device: &doorbird::DeviceSnapshot, kind: MonitorKind) {
    let timestamp = Utc::now();
    record_camera_event(
        state,
        CameraEvent {
            id: format!("doorbird:{}:{}", device.identity, uuid::Uuid::new_v4()),
            camera_id: Some(doorbird::camera_id(&device.identity)),
            camera_name: Some(device.name.clone()),
            kind: match kind {
                MonitorKind::Doorbell => CameraEventKind::Doorbell,
                MonitorKind::Motion => CameraEventKind::Motion,
            },
            detections: vec![],
            score: None,
            started_at: timestamp,
            ended_at: None,
            has_thumbnail: false,
            has_clip: false,
            source_type: "doorbird".into(),
        },
    )
    .await;
}

fn camera(device: &doorbird::DeviceSnapshot) -> CameraDevice {
    let ip_address = reqwest::Url::parse(&device.host).ok().and_then(|url| {
        url.host_str()
            .and_then(|host| host.parse::<IpAddr>().ok())
            .map(|ip| ip.to_string())
    });
    CameraDevice {
        id: doorbird::camera_id(&device.identity),
        name: device.name.clone(),
        model: device.model.clone(),
        integration: "doorbird".into(),
        live_stream_url: None,
        online: device.online,
        recording: false,
        recording_mode: CameraRecordingMode::Never,
        motion_detection: false,
        firmware: device.firmware.clone(),
        ip_address,
        network_client_id: None,
        connected_to: Some("DoorBird LAN API".into()),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: true,
        microphone_enabled: true,
        last_seen: device.online.then(Utc::now),
        channels: Vec::<CameraChannel>::new(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MonitorKind {
    Doorbell,
    Motion,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MonitorUpdate {
    kind: MonitorKind,
    high: bool,
}

fn monitor_updates(buffer: &mut String) -> Vec<MonitorUpdate> {
    let patterns = [
        ("doorbell:H", MonitorKind::Doorbell, true),
        ("doorbell:L", MonitorKind::Doorbell, false),
        ("motionsensor:H", MonitorKind::Motion, true),
        ("motionsensor:L", MonitorKind::Motion, false),
    ];
    let mut updates = Vec::new();
    while let Some((position, pattern, kind, high)) = patterns
        .iter()
        .filter_map(|(pattern, kind, high)| {
            buffer
                .find(pattern)
                .map(|position| (position, *pattern, *kind, *high))
        })
        .min_by_key(|value| value.0)
    {
        buffer.drain(..position + pattern.len());
        updates.push(MonitorUpdate { kind, high });
    }
    if buffer.len() > 64 {
        buffer.drain(..buffer.len() - 64);
    }
    updates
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
    fn multipart_monitor_markers_survive_chunk_boundaries_and_keep_order() {
        let mut buffer = "headers\r\ndoorbe".to_owned();
        assert!(monitor_updates(&mut buffer).is_empty());
        buffer.push_str("ll:H\r\n--part\r\nmotionsensor:H\r\ndoorbell:L");
        assert_eq!(
            monitor_updates(&mut buffer),
            vec![
                MonitorUpdate {
                    kind: MonitorKind::Doorbell,
                    high: true
                },
                MonitorUpdate {
                    kind: MonitorKind::Motion,
                    high: true
                },
                MonitorUpdate {
                    kind: MonitorKind::Doorbell,
                    high: false
                }
            ]
        );
    }
}
