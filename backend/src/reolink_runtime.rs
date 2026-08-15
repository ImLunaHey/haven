mod events;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::Utc;
use tokio::task::JoinHandle;

use crate::{
    AppState,
    config::ReolinkConfig,
    domain::{
        CameraChannel, CameraDetectionKind, CameraDevice, CameraEvent, CameraEventKind,
        CameraRecordingMode, RealtimeEvent,
    },
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::reolink,
};

const PROTOCOL: &str = "reolink";

pub(crate) async fn reolink_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    let mut active_events = HashSet::new();
    let mut events_initialized = false;
    let mut event_workers = Vec::<JoinHandle<()>>::new();
    loop {
        let config = state.config.load().reolink.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            for worker in event_workers.drain(..) {
                worker.abort();
            }
            replace_clients(&state, &config).await;
            spawn_event_workers(&state, &config, &mut event_workers).await;
        }
        if !config.enabled {
            clear(&state, "disabled").await;
            active_events.clear();
            events_initialized = false;
        } else if config.cameras.is_empty() {
            clear(&state, "unconfigured").await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &config, &mut active_events, &mut events_initialized).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(
    state: &AppState,
    config: &ReolinkConfig,
    active_events: &mut HashSet<String>,
    events_initialized: &mut bool,
) {
    let previous = state.reolink_cameras.read().await.clone();
    let mut cameras = Vec::new();
    let mut failures = 0;
    let mut partial_failure = false;
    let mut targets = state.reolink_targets.read().await.clone();
    let mut current_events = HashSet::new();
    for host in &config.cameras {
        let client = state.reolink_clients.read().await.get(&host.id).cloned();
        let result = match client {
            Some(client) => client.poll(&host.name).await,
            None => Err(reolink::ReolinkError::InvalidResponse(
                "Reolink client is unavailable".into(),
            )),
        };
        match result {
            Ok(snapshot) => {
                let mut update = SnapshotUpdate {
                    state,
                    host,
                    previous: &previous,
                    cameras: &mut cameras,
                    targets: &mut targets,
                    active_events,
                    current_events: &mut current_events,
                    events_initialized: *events_initialized,
                };
                partial_failure |= apply_snapshot(&mut update, snapshot).await;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(%error, host_id = %host.id, "Reolink camera update failed; retaining the last inventory");
                retain_failed_host(state, &host.id, &previous, &mut cameras).await;
            }
        }
    }
    cameras.sort_by(|left, right| left.id.cmp(&right.id));
    *active_events = current_events;
    *events_initialized = true;
    *state.reolink_targets.write().await = targets;
    let changed = *state.reolink_cameras.read().await != cameras;
    *state.reolink_cameras.write().await = cameras;
    *state.reolink_status.write().await =
        status(failures, partial_failure, config.cameras.len()).into();
    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

struct SnapshotUpdate<'a> {
    state: &'a AppState,
    host: &'a crate::config::ReolinkHostConfig,
    previous: &'a [CameraDevice],
    cameras: &'a mut Vec<CameraDevice>,
    targets: &'a mut std::collections::HashMap<String, reolink::ChannelTarget>,
    active_events: &'a HashSet<String>,
    current_events: &'a mut HashSet<String>,
    events_initialized: bool,
}

async fn apply_snapshot(update: &mut SnapshotUpdate<'_>, snapshot: reolink::HostSnapshot) -> bool {
    let partial_failure = snapshot.partial_failure;
    let mut host_addresses = HashSet::new();
    for channel in snapshot.channels {
        let address =
            reolink::camera_address(&update.host.id, channel.channel, channel.uid.as_deref());
        host_addresses.insert(address.clone());
        if !channel.refresh_succeeded
            && let Some(camera) = update
                .previous
                .iter()
                .find(|camera| camera.id == address)
                .cloned()
        {
            update.cameras.push(camera);
            continue;
        }
        ingest_observations_with_metadata(
            update.state,
            &address,
            &channel.name,
            PROTOCOL,
            None,
            Some("Reolink".into()),
            Some(channel.model.clone()),
            reolink::observations(&channel),
        )
        .await;
        update.targets.insert(
            address.clone(),
            reolink::ChannelTarget {
                host_id: update.host.id.clone(),
                channel: channel.channel,
                stream_url: channel.stream_url.clone(),
            },
        );
        collect_events(
            update.state,
            &address,
            &channel,
            update.active_events,
            update.current_events,
            update.events_initialized,
        )
        .await;
        update
            .cameras
            .push(camera_device(update.host, channel, address));
    }
    update
        .targets
        .retain(|id, target| target.host_id != update.host.id || host_addresses.contains(id));
    partial_failure
}

async fn retain_failed_host(
    state: &AppState,
    host_id: &str,
    previous: &[CameraDevice],
    cameras: &mut Vec<CameraDevice>,
) {
    for mut camera in previous
        .iter()
        .filter(|camera| camera.connected_to_id.as_deref() == Some(host_id))
        .cloned()
    {
        camera.online = false;
        ingest_availability(state, &camera.id, false, PROTOCOL).await;
        cameras.push(camera);
    }
}

fn camera_device(
    host: &crate::config::ReolinkHostConfig,
    channel: reolink::ChannelSnapshot,
    id: String,
) -> CameraDevice {
    let motion = channel.observations.iter().any(|item| {
        item.kind == crate::domain::CapabilityKind::Motion
            && item.value == crate::domain::CapabilityValue::Boolean(true)
    });
    CameraDevice {
        id: id.clone(),
        name: channel.name,
        model: channel.model,
        integration: PROTOCOL.into(),
        live_stream_url: channel
            .stream_url
            .as_ref()
            .map(|_| format!("/api/cameras/{id}/reolink/stream")),
        online: channel.online,
        recording: channel.recording,
        recording_mode: if channel.recording {
            CameraRecordingMode::Detections
        } else {
            CameraRecordingMode::Never
        },
        motion_detection: motion,
        firmware: channel.firmware,
        ip_address: Some(host.host.clone()),
        network_client_id: None,
        connected_to: Some("Direct local Reolink API".into()),
        connected_to_id: Some(host.id.clone()),
        poe_power_w: None,
        has_smart_detect: channel.has_smart_detect,
        has_package_camera: false,
        has_speaker: channel.has_speaker,
        microphone_enabled: true,
        last_seen: channel.online.then(Utc::now),
        channels: vec![CameraChannel {
            id: channel.channel,
            name: "Snapshot".into(),
            width: 1920,
            height: 1080,
            fps: 1,
        }],
    }
}

async fn collect_events(
    state: &AppState,
    camera_id: &str,
    channel: &reolink::ChannelSnapshot,
    previous: &HashSet<String>,
    current: &mut HashSet<String>,
    initialized: bool,
) {
    let mut detected = channel.detections.clone();
    detected.sort();
    let signature = if channel.visitor {
        Some(("doorbell".to_owned(), CameraEventKind::Doorbell, vec![]))
    } else if !detected.is_empty() {
        Some((
            detected.join("+"),
            CameraEventKind::SmartDetection,
            detected.iter().map(|value| detection(value)).collect(),
        ))
    } else if channel.motion {
        Some(("motion".to_owned(), CameraEventKind::Motion, vec![]))
    } else {
        None
    };
    let Some((event_type, kind, detections)) = signature else {
        return;
    };
    let key = format!("{camera_id}:{event_type}");
    current.insert(key.clone());
    if !initialized || previous.contains(&key) {
        return;
    }
    let now = Utc::now();
    crate::camera_event_runtime::record_camera_event(
        state,
        CameraEvent {
            id: format!(
                "reolink:{}:{}",
                now.timestamp_millis(),
                stable_suffix(camera_id)
            ),
            camera_id: Some(camera_id.into()),
            camera_name: Some(channel.name.clone()),
            kind,
            detections,
            score: None,
            started_at: now,
            ended_at: None,
            has_thumbnail: true,
            has_clip: false,
            source_type: "reolink".into(),
        },
    )
    .await;
}

fn detection(value: &str) -> CameraDetectionKind {
    match value.to_ascii_lowercase().as_str() {
        "people" | "person" => CameraDetectionKind::Person,
        "vehicle" => CameraDetectionKind::Vehicle,
        "dog_cat" | "animal" | "pet" => CameraDetectionKind::Animal,
        "package" => CameraDetectionKind::Package,
        _ => CameraDetectionKind::Other,
    }
}

fn stable_suffix(value: &str) -> String {
    value
        .bytes()
        .fold(0_u64, |hash, byte| {
            hash.wrapping_mul(1_099_511_628_211)
                .wrapping_add(byte as u64)
        })
        .to_string()
}

async fn clear(state: &AppState, status: &str) {
    *state.reolink_status.write().await = status.into();
    state.reolink_targets.write().await.clear();
    if !state.reolink_cameras.read().await.is_empty() {
        state.reolink_cameras.write().await.clear();
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

async fn replace_clients(state: &AppState, config: &ReolinkConfig) {
    let clients =
        if config.enabled {
            config
            .cameras
            .iter()
            .filter_map(|host| match reolink::Client::new(host, config.timeout_seconds) {
                Ok(client) => Some((host.id.clone(), Arc::new(client))),
                Err(error) => {
                    tracing::warn!(host_id = %host.id, %error, "Reolink client setup failed");
                    None
                }
            })
            .collect::<HashMap<_, _>>()
        } else {
            HashMap::new()
        };
    *state.reolink_clients.write().await = clients;
    state.reolink_event_hosts.write().await.clear();
    state.reolink_event_supported_hosts.write().await.clear();
}

async fn spawn_event_workers(
    state: &AppState,
    config: &ReolinkConfig,
    workers: &mut Vec<JoinHandle<()>>,
) {
    if !config.enabled {
        return;
    }
    let clients = state.reolink_clients.read().await;
    for host in &config.cameras {
        let Some(client) = clients.get(&host.id).cloned() else {
            continue;
        };
        let worker_state = state.clone();
        let host_id = host.id.clone();
        let timeout_seconds = config.timeout_seconds.max(PULL_TIMEOUT_SECONDS + 1);
        workers.push(tokio::spawn(async move {
            events::supervise(worker_state, host_id, client, timeout_seconds).await;
        }));
    }
}

const PULL_TIMEOUT_SECONDS: u64 = 5;

fn status(failures: usize, partial_failure: bool, total: usize) -> &'static str {
    if failures >= total {
        "error"
    } else if failures > 0 || partial_failure {
        "degraded"
    } else {
        "connected"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_partial_host_failure_as_degraded() {
        assert_eq!(status(0, false, 2), "connected");
        assert_eq!(status(0, true, 1), "degraded");
        assert_eq!(status(1, false, 2), "degraded");
        assert_eq!(status(2, false, 2), "error");
    }
}
