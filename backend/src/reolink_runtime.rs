use std::time::{Duration, Instant};

use chrono::Utc;

use crate::{
    AppState,
    config::ReolinkConfig,
    domain::{CameraChannel, CameraDevice, CameraRecordingMode, RealtimeEvent},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::reolink,
};

const PROTOCOL: &str = "reolink";

pub(crate) async fn reolink_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().reolink.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            clear(&state, "disabled").await;
        } else if config.cameras.is_empty() {
            clear(&state, "unconfigured").await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, config: &ReolinkConfig) {
    let previous = state.reolink_cameras.read().await.clone();
    let mut cameras = Vec::new();
    let mut failures = 0;
    for host in &config.cameras {
        let result = match reolink::Client::new(host, config.timeout_seconds) {
            Ok(client) => client.poll(&host.name).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(snapshot) => {
                for channel in snapshot.channels {
                    let address = reolink::camera_address(&host.id, channel.channel);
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
                    cameras.push(camera_device(host, channel));
                }
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(%error, host_id = %host.id, "Reolink camera update failed; retaining the last inventory");
                let prefix = format!("reolink:{}:", host.id);
                for mut camera in previous
                    .iter()
                    .filter(|camera| camera.id.starts_with(&prefix))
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
) -> CameraDevice {
    let id = reolink::camera_address(&host.id, channel.channel);
    let motion = channel.observations.iter().any(|item| {
        item.kind == crate::domain::CapabilityKind::Motion
            && item.value == crate::domain::CapabilityValue::Boolean(true)
    });
    CameraDevice {
        id: id.clone(),
        name: channel.name,
        model: channel.model,
        integration: PROTOCOL.into(),
        live_stream_url: None,
        online: channel.online,
        recording: false,
        recording_mode: CameraRecordingMode::Never,
        motion_detection: motion,
        firmware: channel.firmware,
        ip_address: Some(host.host.clone()),
        network_client_id: None,
        connected_to: Some("Direct local Reolink API".into()),
        connected_to_id: None,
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

async fn clear(state: &AppState, status: &str) {
    *state.reolink_status.write().await = status.into();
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
