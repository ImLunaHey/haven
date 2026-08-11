use super::capabilities;
use crate::{
    AppState,
    config::{OnvifCameraConfig, OnvifConfig},
    domain::{
        CameraChannel, CameraDevice, CameraRecordingMode, CapabilityKind, CapabilityValue,
        RealtimeEvent,
    },
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::{ObservedCapability, onvif},
    onvif_state::OnvifRuntimeCamera,
};
use anyhow::{Context, Result};
use chrono::Utc;
use reqwest::Url;

pub(super) async fn inspect(
    config: &OnvifConfig,
    target: &OnvifCameraConfig,
) -> Result<OnvifRuntimeCamera> {
    let device_service = Url::parse(target.device_service.trim())?;
    let credentials = (!target.username.is_empty()).then(|| onvif::Credentials {
        username: target.username.clone(),
        password: target.password.clone(),
    });
    let client = onvif::ServiceClient::new(
        &device_service,
        credentials,
        target.verify_tls,
        config.timeout_seconds,
    )?;
    let (information, endpoints) = tokio::try_join!(
        onvif::information(&client, &device_service),
        onvif::capabilities(&client, &device_service)
    )?;
    let media_endpoint = endpoints
        .media
        .as_ref()
        .context("ONVIF camera does not expose the Media service")?;
    let profiles = onvif::profiles(&client, media_endpoint).await?;
    let profile = select_profile(&profiles, &target.preferred_profile)?.clone();
    let ((snapshot_uri, stream_uri), (presets, auxiliary_commands), imaging) = tokio::join!(
        media_uris(&client, media_endpoint, &profile.token),
        ptz_details(&client, &endpoints, &profile),
        imaging_details(&client, &endpoints, &profile),
    );
    anyhow::ensure!(
        snapshot_uri.is_some() || stream_uri.is_some(),
        "ONVIF camera did not provide a usable snapshot or stream URI"
    );
    let wiper_active = capabilities::supports_wiper(&auxiliary_commands).then_some(false);
    let id = onvif::address(&target.id);
    let camera = camera_device(
        &id,
        target,
        &information,
        &endpoints,
        &profiles,
        snapshot_uri.is_some(),
        stream_uri.is_some(),
    );
    Ok(OnvifRuntimeCamera {
        id: id.clone(),
        address: id,
        config: target.clone(),
        client,
        information,
        endpoints,
        profile,
        profiles,
        presets,
        imaging,
        auxiliary_commands,
        wiper_active,
        snapshot_uri,
        stream_uri,
        device: camera,
    })
}

async fn media_uris(
    client: &onvif::ServiceClient,
    endpoint: &Url,
    profile_token: &str,
) -> (Option<Url>, Option<Url>) {
    tokio::join!(
        async {
            onvif::snapshot_uri(client, endpoint, profile_token)
                .await
                .ok()
        },
        async {
            onvif::stream_uri(client, endpoint, profile_token)
                .await
                .ok()
        },
    )
}

async fn ptz_details(
    client: &onvif::ServiceClient,
    endpoints: &onvif::ServiceEndpoints,
    profile: &onvif::MediaProfile,
) -> (Vec<onvif::PtzPreset>, Vec<String>) {
    let Some(endpoint) = endpoints.ptz.as_ref() else {
        return (Vec::new(), Vec::new());
    };
    let presets = async {
        if profile.ptz_configuration_token.is_some() {
            onvif::ptz_presets(client, endpoint, &profile.token)
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    };
    let auxiliary = async {
        onvif::ptz_auxiliary_commands(client, endpoint)
            .await
            .unwrap_or_default()
    };
    tokio::join!(presets, auxiliary)
}

async fn imaging_details(
    client: &onvif::ServiceClient,
    endpoints: &onvif::ServiceEndpoints,
    profile: &onvif::MediaProfile,
) -> Option<onvif::ImagingSnapshot> {
    let endpoint = endpoints.imaging.as_ref()?;
    let source_token = profile.video_source_token.as_deref()?;
    onvif::imaging_snapshot(client, endpoint, source_token)
        .await
        .ok()
}

pub(super) async fn ingest(state: &AppState, camera: &OnvifRuntimeCamera) {
    ingest_observations_with_metadata(
        state,
        &camera.address,
        &camera.config.name,
        "onvif",
        None,
        camera.information.manufacturer.clone(),
        camera.information.model.clone(),
        capabilities::observations(camera),
    )
    .await;
}

pub(super) async fn mark_offline(state: &AppState, id: &str, address: &str) {
    ingest_availability(state, address, false, "onvif").await;
    if state.onvif.mark_offline(id).await {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

pub(super) async fn ingest_event_state(
    state: &AppState,
    camera: &OnvifRuntimeCamera,
    event: &onvif::OnvifEvent,
) {
    let Some(active) = event.active() else {
        return;
    };
    let lower = event.topic.to_ascii_lowercase();
    let kind = if lower.contains("motion") {
        CapabilityKind::Motion
    } else if lower.contains("digitalinput") || lower.contains("input") {
        CapabilityKind::Contact
    } else {
        return;
    };
    ingest_observations_with_metadata(
        state,
        &camera.address,
        &camera.config.name,
        "onvif",
        None,
        None,
        Some(camera.device.model.clone()),
        vec![ObservedCapability {
            name: None,
            kind,
            value: CapabilityValue::Boolean(active),
            unit: None,
            writable: false,
            options: vec![],
        }],
    )
    .await;
}

fn select_profile<'a>(
    profiles: &'a [onvif::MediaProfile],
    preferred: &str,
) -> Result<&'a onvif::MediaProfile> {
    if !preferred.trim().is_empty() {
        return profiles
            .iter()
            .find(|profile| profile.token == preferred.trim())
            .context("configured ONVIF profile was not reported by the camera");
    }
    profiles
        .iter()
        .max_by_key(|profile| {
            let encoding = profile
                .encoding
                .as_deref()
                .is_some_and(|encoding| encoding.eq_ignore_ascii_case("h264"));
            (
                encoding,
                profile.width.unwrap_or(0) as u64 * profile.height.unwrap_or(0) as u64,
            )
        })
        .context("ONVIF camera reported no media profiles")
}

#[allow(clippy::too_many_arguments)]
fn camera_device(
    id: &str,
    target: &OnvifCameraConfig,
    information: &onvif::DeviceInformation,
    endpoints: &onvif::ServiceEndpoints,
    profiles: &[onvif::MediaProfile],
    has_snapshot: bool,
    has_stream: bool,
) -> CameraDevice {
    let model = match (&information.manufacturer, &information.model) {
        (Some(manufacturer), Some(model)) => format!("{manufacturer} {model}"),
        (None, Some(model)) => model.clone(),
        (Some(manufacturer), None) => manufacturer.clone(),
        _ => "ONVIF camera".into(),
    };
    let channels = profiles
        .iter()
        .take(32)
        .enumerate()
        .map(|(index, profile)| CameraChannel {
            id: index as u8,
            name: if profile.name.is_empty() {
                format!("Profile {}", index + 1)
            } else {
                profile.name.clone()
            },
            width: profile.width.unwrap_or(1280),
            height: profile.height.unwrap_or(720),
            fps: profile.frame_rate.unwrap_or(15).clamp(1, 60),
        })
        .collect();
    let endpoint = Url::parse(&target.device_service).ok();
    CameraDevice {
        id: id.into(),
        name: target.name.clone(),
        model,
        integration: "onvif".into(),
        live_stream_url: has_stream.then(|| format!("/api/cameras/{id}/stream")),
        online: true,
        recording: false,
        recording_mode: CameraRecordingMode::Never,
        motion_detection: target.events_enabled && endpoints.events.is_some(),
        firmware: information.firmware_version.clone(),
        ip_address: endpoint.and_then(|endpoint| endpoint.host_str().map(str::to_owned)),
        network_client_id: None,
        connected_to: Some(
            if has_snapshot {
                "Native ONVIF · live and snapshots"
            } else {
                "Native ONVIF · live stream"
            }
            .into(),
        ),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: profiles
            .iter()
            .any(|profile| profile.audio_output_token.is_some()),
        microphone_enabled: profiles
            .iter()
            .any(|profile| profile.audio_source_token.is_some()),
        last_seen: Some(Utc::now()),
        channels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_h264_high_resolution_unless_a_profile_is_explicit() {
        let profiles = vec![
            onvif::MediaProfile {
                token: "jpeg".into(),
                width: Some(3840),
                height: Some(2160),
                encoding: Some("JPEG".into()),
                ..Default::default()
            },
            onvif::MediaProfile {
                token: "main".into(),
                width: Some(1920),
                height: Some(1080),
                encoding: Some("H264".into()),
                ..Default::default()
            },
            onvif::MediaProfile {
                token: "sub".into(),
                width: Some(640),
                height: Some(360),
                encoding: Some("H264".into()),
                ..Default::default()
            },
        ];
        assert_eq!(
            select_profile(&profiles, "").expect("profile").token,
            "main"
        );
        assert_eq!(
            select_profile(&profiles, "sub").expect("profile").token,
            "sub"
        );
        assert!(select_profile(&profiles, "missing").is_err());
    }
}
