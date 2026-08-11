use super::{capabilities, media};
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
use anyhow::Result;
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
    let media = media::select(&client, &endpoints, &target.preferred_profile).await?;
    let ((presets, auxiliary_commands), imaging, recording_inventory) = tokio::join!(
        ptz_details(&client, &endpoints, &media.profile),
        imaging_details(&client, &endpoints, &media.profile),
        onvif::recording_inventory(
            &client,
            endpoints.recording.as_ref(),
            endpoints.search.as_ref(),
        ),
    );
    let wiper_active = capabilities::supports_wiper(&auxiliary_commands).then_some(false);
    let id = onvif::address(&target.id);
    let camera = camera_device(
        &id,
        target,
        &information,
        &endpoints,
        &media.profiles,
        media.snapshot_uri.is_some(),
        media.stream_uri.is_some(),
        recording_inventory
            .recordings
            .iter()
            .any(|recording| recording.status == Some(onvif::RecordingStatus::Recording)),
    );
    Ok(OnvifRuntimeCamera {
        id: id.clone(),
        address: id,
        config: target.clone(),
        client,
        information,
        endpoints,
        media_version: media.version,
        profile: media.profile,
        profiles: media.profiles,
        presets,
        imaging,
        auxiliary_commands,
        wiper_active,
        recording_inventory,
        snapshot_uri: media.snapshot_uri,
        stream_uri: media.stream_uri,
        device: camera,
    })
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

#[allow(clippy::too_many_arguments)]
fn camera_device(
    id: &str,
    target: &OnvifCameraConfig,
    information: &onvif::DeviceInformation,
    endpoints: &onvif::ServiceEndpoints,
    profiles: &[onvif::MediaProfile],
    has_snapshot: bool,
    has_stream: bool,
    recording_active: bool,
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
        recording: recording_active,
        recording_mode: if recording_active {
            CameraRecordingMode::Always
        } else {
            CameraRecordingMode::Never
        },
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
