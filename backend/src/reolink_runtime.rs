use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use chrono::Utc;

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
    loop {
        let config = state.config.load().reolink.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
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
    let mut targets = state.reolink_targets.read().await.clone();
    let mut current_events = HashSet::new();
    for host in &config.cameras {
        let result = match reolink::Client::new(host, config.timeout_seconds) {
            Ok(client) => client.poll(&host.name).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(snapshot) => {
                targets.retain(|_, target| target.host_id != host.id);
                for channel in snapshot.channels {
                    let address =
                        reolink::camera_address(&host.id, channel.channel, channel.uid.as_deref());
                    ingest_observations_with_metadata(
                        state,
                        &address,
                        &channel.name,
                        PROTOCOL,
                        None,
                        Some("Reolink".into()),
                        Some(channel.model.clone()),
                        reolink::observations(&channel),
                    )
                    .await;
                    targets.insert(
                        address.clone(),
                        reolink::ChannelTarget {
                            host_id: host.id.clone(),
                            channel: channel.channel,
                            stream_url: channel.stream_url.clone(),
                        },
                    );
                    collect_events(
                        state,
                        &address,
                        &channel,
                        active_events,
                        &mut current_events,
                        *events_initialized,
                    )
                    .await;
                    cameras.push(camera_device(host, channel, address));
                }
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(%error, host_id = %host.id, "Reolink camera update failed; retaining the last inventory");
                for mut camera in previous
                    .iter()
                    .filter(|camera| camera.connected_to_id.as_deref() == Some(&host.id))
                    .cloned()
                {
                    camera.online = false;
                    ingest_availability(state, &camera.id, false, PROTOCOL).await;
                    cameras.push(camera);
                }
            }
        }
    }
    cameras.sort_by(|left, right| left.id.cmp(&right.id));
    *active_events = current_events;
    *events_initialized = true;
    *state.reolink_targets.write().await = targets;
    let changed = *state.reolink_cameras.read().await != cameras;
    *state.reolink_cameras.write().await = cameras;
    *state.reolink_status.write().await = status(failures, config.cameras.len()).into();
    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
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

fn status(failures: usize, total: usize) -> &'static str {
    match failures {
        0 => "connected",
        count if count == total => "error",
        _ => "degraded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_partial_host_failure_as_degraded() {
        assert_eq!(status(0, 2), "connected");
        assert_eq!(status(1, 2), "degraded");
        assert_eq!(status(2, 2), "error");
    }
}
