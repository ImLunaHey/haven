use crate::{
    AppState,
    config::{GenericCameraConfig, GenericCameraTargetConfig},
    domain::{
        CameraChannel, CameraDevice, CameraRecordingMode, CapabilityKind, CapabilityValue,
        RealtimeEvent,
    },
    integration_ingest::ingest_observations_with_metadata,
    integrations::{ObservedCapability, generic_camera},
};
use chrono::Utc;
use std::{collections::HashSet, time::Instant};

pub(crate) async fn generic_camera_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().generic_camera.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_discoveries(&state, &config).await;
        }
        if !config.enabled {
            clear_cameras(&state, "disabled").await;
        } else if config.cameras.is_empty() {
            clear_cameras(&state, "unconfigured").await;
        } else if changed
            || last_poll.is_none_or(|last| {
                last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
            })
        {
            last_poll = Some(Instant::now());
            poll_cameras(&state, &config).await;
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn reconcile_discoveries(state: &AppState, config: &GenericCameraConfig) {
    let addresses = config
        .cameras
        .iter()
        .map(|target| generic_camera::camera_id(&target.id))
        .collect::<HashSet<_>>();
    state.discoveries.write().await.retain(|device| {
        device.protocol != "generic_camera" || addresses.contains(&device.address)
    });
}

async fn clear_cameras(state: &AppState, status: &str) {
    *state.generic_camera_status.write().await = status.into();
    if !state.generic_cameras.read().await.is_empty() {
        state.generic_cameras.write().await.clear();
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

async fn poll_cameras(state: &AppState, config: &GenericCameraConfig) {
    let mut cameras = Vec::with_capacity(config.cameras.len());
    let mut failures = 0;
    for target in &config.cameras {
        let (camera, online) = poll_camera(&config.ffmpeg_path, target).await;
        failures += usize::from(!online);
        ingest_camera(state, target, &camera.id, online).await;
        cameras.push(camera);
    }
    let changed = *state.generic_cameras.read().await != cameras;
    *state.generic_cameras.write().await = cameras;
    *state.generic_camera_status.write().await =
        camera_status(failures, config.cameras.len()).into();
    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

async fn poll_camera(
    ffmpeg_path: &str,
    target: &GenericCameraTargetConfig,
) -> (CameraDevice, bool) {
    let online = camera_online(ffmpeg_path, target).await;
    (camera_device(target, online), online)
}

async fn camera_online(ffmpeg_path: &str, target: &GenericCameraTargetConfig) -> bool {
    let health = if target.snapshot_url.is_empty() {
        if target.stream_url.is_empty() {
            generic_camera::request_rtsp_snapshot(ffmpeg_path, target)
                .await
                .map(|_| ())
        } else {
            generic_camera::request_stream(target)
                .await
                .map(|response| {
                    drop(response);
                })
        }
    } else {
        generic_camera::request_snapshot(target)
            .await
            .map(|response| {
                drop(response);
            })
    };
    match health {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(camera = %target.id, %error, "generic camera health check failed");
            false
        }
    }
}

fn camera_device(target: &GenericCameraTargetConfig, online: bool) -> CameraDevice {
    let id = generic_camera::camera_id(&target.id);
    let has_live_stream = !target.stream_url.is_empty() || !target.rtsp_url.is_empty();
    let live_stream_url = has_live_stream.then(|| format!("/api/cameras/{id}/stream"));
    let uses_rtsp = !target.rtsp_url.is_empty();
    CameraDevice {
        id,
        name: target.name.clone(),
        model: if uses_rtsp {
            "Generic RTSP camera"
        } else {
            "Generic HTTP camera"
        }
        .into(),
        integration: "generic_camera".into(),
        live_stream_url,
        online,
        recording: false,
        recording_mode: CameraRecordingMode::Never,
        motion_detection: false,
        firmware: None,
        ip_address: None,
        network_client_id: None,
        connected_to: Some(
            if uses_rtsp {
                "Local RTSP via Haven"
            } else {
                "Direct local HTTP"
            }
            .into(),
        ),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: false,
        microphone_enabled: false,
        last_seen: online.then(Utc::now),
        channels: vec![CameraChannel {
            id: 0,
            name: if uses_rtsp {
                "Live RTSP"
            } else if target.stream_url.is_empty() {
                "Snapshot"
            } else {
                "Live MJPEG"
            }
            .into(),
            width: target.width,
            height: target.height,
            fps: target.fps,
        }],
    }
}

async fn ingest_camera(
    state: &AppState,
    target: &GenericCameraTargetConfig,
    id: &str,
    online: bool,
) {
    ingest_observations_with_metadata(
        state,
        id,
        &target.name,
        "generic_camera",
        None,
        Some("Generic".into()),
        Some("HTTP camera".into()),
        vec![
            ObservedCapability {
                name: None,
                kind: CapabilityKind::CameraStream,
                value: CapabilityValue::Text(
                    if target.stream_url.is_empty() && target.rtsp_url.is_empty() {
                        format!("/api/cameras/{id}/snapshot")
                    } else {
                        format!("/api/cameras/{id}/stream")
                    },
                ),
                unit: None,
                writable: false,
                options: vec![],
            },
            ObservedCapability {
                name: None,
                kind: CapabilityKind::Connectivity,
                value: CapabilityValue::Boolean(online),
                unit: None,
                writable: false,
                options: vec![],
            },
        ],
    )
    .await;
}

fn camera_status(failures: usize, total: usize) -> &'static str {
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
    fn camera_health_distinguishes_partial_and_total_failure() {
        assert_eq!(camera_status(0, 2), "connected");
        assert_eq!(camera_status(1, 2), "degraded");
        assert_eq!(camera_status(2, 2), "error");
    }

    #[test]
    fn rtsp_camera_projects_a_private_live_view() {
        let target = GenericCameraTargetConfig {
            id: "driveway".into(),
            name: "Driveway".into(),
            rtsp_url: "rtsp://user:password@camera.local/live".into(),
            ..GenericCameraTargetConfig::default()
        };
        let camera = camera_device(&target, true);
        assert_eq!(camera.model, "Generic RTSP camera");
        assert_eq!(
            camera.live_stream_url.as_deref(),
            Some("/api/cameras/generic:driveway/stream")
        );
        assert_eq!(camera.channels[0].name, "Live RTSP");
        assert!(
            !camera
                .live_stream_url
                .as_deref()
                .is_some_and(|url| url.contains("password"))
        );
    }
}
