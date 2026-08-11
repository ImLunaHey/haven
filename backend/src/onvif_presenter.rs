use crate::{
    integrations::onvif,
    onvif_models::{
        OnvifCameraDetails, OnvifImagingInfo, OnvifImagingRange, OnvifInfraredMode,
        OnvifMediaProfileInfo, OnvifMediaServiceVersion, OnvifPtzPresetInfo, OnvifRecordingInfo,
        OnvifRecordingStatus, OnvifRecordingTrackInfo, OnvifRecordingTrackType,
    },
    onvif_state::OnvifRuntimeCamera,
};

pub(crate) fn details(
    camera_id: String,
    camera: &OnvifRuntimeCamera,
    event_connected: bool,
) -> OnvifCameraDetails {
    OnvifCameraDetails {
        camera_id,
        media_service_version: match camera.media_version {
            onvif::MediaVersion::One => OnvifMediaServiceVersion::Media1,
            onvif::MediaVersion::Two => OnvifMediaServiceVersion::Media2,
        },
        manufacturer: camera.information.manufacturer.clone(),
        model: camera.information.model.clone(),
        firmware_version: camera.information.firmware_version.clone(),
        serial_number: camera.information.serial_number.clone(),
        hardware_id: camera.information.hardware_id.clone(),
        events_supported: camera.config.events_enabled && camera.endpoints.events.is_some(),
        event_connected,
        ptz_supported: camera.endpoints.ptz.is_some()
            && camera.profile.ptz_configuration_token.is_some(),
        snapshot_available: camera.snapshot_uri.is_some(),
        stream_available: camera.stream_uri.is_some(),
        recording_supported: camera.endpoints.recording.is_some()
            || camera.endpoints.search.is_some(),
        recording_search_supported: camera.endpoints.search.is_some(),
        recording_search_complete: camera.recording_inventory.search_complete,
        replay_supported: camera.endpoints.replay.is_some(),
        recordings: camera
            .recording_inventory
            .recordings
            .iter()
            .map(recording_info)
            .collect(),
        imaging: imaging_info(camera),
        profiles: camera
            .profiles
            .iter()
            .map(|profile| OnvifMediaProfileInfo {
                token: profile.token.clone(),
                name: profile.name.clone(),
                encoding: profile.encoding.clone(),
                width: profile.width,
                height: profile.height,
                frame_rate: profile.frame_rate,
                has_microphone: profile.audio_source_token.is_some(),
                has_speaker: profile.audio_output_token.is_some(),
                has_ptz: profile.ptz_configuration_token.is_some(),
                selected: profile.token == camera.profile.token,
            })
            .collect(),
        presets: camera
            .presets
            .iter()
            .map(|preset| OnvifPtzPresetInfo {
                token: preset.token.clone(),
                name: preset.name.clone(),
            })
            .collect(),
    }
}

fn recording_info(recording: &onvif::Recording) -> OnvifRecordingInfo {
    OnvifRecordingInfo {
        id: onvif::recording_id(&recording.token),
        name: recording
            .name
            .clone()
            .or_else(|| recording.content.clone())
            .unwrap_or_else(|| "Camera recording".into()),
        location: recording.location.clone(),
        description: recording.description.clone(),
        content: recording.content.clone(),
        maximum_retention_time: recording.maximum_retention_time.clone(),
        earliest_recording: recording.earliest_recording,
        latest_recording: recording.latest_recording,
        status: recording.status.map(recording_status),
        tracks: recording
            .tracks
            .iter()
            .map(|track| OnvifRecordingTrackInfo {
                kind: track.kind.map(recording_track_type),
                description: track.description.clone(),
                data_from: track.data_from,
                data_to: track.data_to,
            })
            .collect(),
    }
}

fn recording_status(status: onvif::RecordingStatus) -> OnvifRecordingStatus {
    match status {
        onvif::RecordingStatus::Initiated => OnvifRecordingStatus::Initiated,
        onvif::RecordingStatus::Recording => OnvifRecordingStatus::Recording,
        onvif::RecordingStatus::Stopped => OnvifRecordingStatus::Stopped,
        onvif::RecordingStatus::Removing => OnvifRecordingStatus::Removing,
        onvif::RecordingStatus::Removed => OnvifRecordingStatus::Removed,
        onvif::RecordingStatus::Unknown => OnvifRecordingStatus::Unknown,
    }
}

fn recording_track_type(kind: onvif::RecordingTrackType) -> OnvifRecordingTrackType {
    match kind {
        onvif::RecordingTrackType::Video => OnvifRecordingTrackType::Video,
        onvif::RecordingTrackType::Audio => OnvifRecordingTrackType::Audio,
        onvif::RecordingTrackType::Metadata => OnvifRecordingTrackType::Metadata,
        onvif::RecordingTrackType::Extended => OnvifRecordingTrackType::Extended,
        onvif::RecordingTrackType::Unknown => OnvifRecordingTrackType::Unknown,
    }
}

fn imaging_info(camera: &OnvifRuntimeCamera) -> Option<OnvifImagingInfo> {
    let imaging = camera.imaging.as_ref();
    let settings = imaging.map(|imaging| &imaging.settings);
    let options = imaging.map(|imaging| &imaging.options);
    (imaging.is_some() || camera.wiper_active.is_some()).then(|| OnvifImagingInfo {
        brightness: imaging_range(
            settings.and_then(|settings| settings.brightness),
            options.and_then(|options| options.brightness),
        ),
        color_saturation: imaging_range(
            settings.and_then(|settings| settings.color_saturation),
            options.and_then(|options| options.color_saturation),
        ),
        contrast: imaging_range(
            settings.and_then(|settings| settings.contrast),
            options.and_then(|options| options.contrast),
        ),
        sharpness: imaging_range(
            settings.and_then(|settings| settings.sharpness),
            options.and_then(|options| options.sharpness),
        ),
        infrared_mode: settings
            .and_then(|settings| settings.ir_cut_filter)
            .map(infrared_mode),
        infrared_modes: options
            .map(|options| {
                options
                    .ir_cut_filter
                    .iter()
                    .copied()
                    .map(infrared_mode)
                    .collect()
            })
            .unwrap_or_default(),
        autofocus_enabled: settings
            .and_then(|settings| settings.autofocus)
            .map(|mode| mode == onvif::AutoFocusMode::Auto),
        autofocus_supported: options.is_some_and(|options| options.autofocus.len() > 1),
        wiper_active: camera.wiper_active,
    })
}

fn imaging_range(
    value: Option<f32>,
    range: Option<onvif::ImagingFloatRange>,
) -> Option<OnvifImagingRange> {
    Some(OnvifImagingRange {
        value: value?,
        minimum: range?.min,
        maximum: range?.max,
    })
}

fn infrared_mode(mode: onvif::IrCutFilterMode) -> OnvifInfraredMode {
    match mode {
        onvif::IrCutFilterMode::Auto => OnvifInfraredMode::Auto,
        onvif::IrCutFilterMode::On => OnvifInfraredMode::Day,
        onvif::IrCutFilterMode::Off => OnvifInfraredMode::Night,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::OnvifCameraConfig,
        domain::{CameraDevice, CameraRecordingMode},
        integrations::onvif::{
            AutoFocusMode, ImagingFloatRange, ImagingOptions, ImagingSettings, ImagingSnapshot,
            IrCutFilterMode, MediaProfile, ServiceClient, ServiceEndpoints,
        },
    };
    use reqwest::Url;

    fn camera() -> OnvifRuntimeCamera {
        let endpoint = Url::parse("http://10.0.0.20/onvif/device_service").expect("URL");
        OnvifRuntimeCamera {
            id: "onvif:front".into(),
            address: "onvif:front".into(),
            config: OnvifCameraConfig::default(),
            client: ServiceClient::new(&endpoint, None, true, 2).expect("client"),
            information: onvif::DeviceInformation::default(),
            endpoints: ServiceEndpoints::default(),
            media_version: onvif::MediaVersion::One,
            profile: MediaProfile::default(),
            profiles: vec![],
            presets: vec![],
            imaging: None,
            auxiliary_commands: vec![],
            wiper_active: None,
            recording_inventory: onvif::RecordingInventory::default(),
            snapshot_uri: None,
            stream_uri: None,
            device: CameraDevice {
                id: "onvif:front".into(),
                name: "Front".into(),
                model: "Camera".into(),
                integration: "onvif".into(),
                live_stream_url: None,
                online: true,
                recording: false,
                recording_mode: CameraRecordingMode::Never,
                motion_detection: false,
                firmware: None,
                ip_address: None,
                network_client_id: None,
                connected_to: None,
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: false,
                has_package_camera: false,
                has_speaker: false,
                microphone_enabled: false,
                last_seen: None,
                channels: vec![],
            },
        }
    }

    #[test]
    fn exposes_only_camera_advertised_imaging_ranges_and_modes() {
        let mut camera = camera();
        camera.imaging = Some(ImagingSnapshot {
            settings: ImagingSettings {
                brightness: Some(42.0),
                ir_cut_filter: Some(IrCutFilterMode::Auto),
                autofocus: Some(AutoFocusMode::Auto),
                ..Default::default()
            },
            options: ImagingOptions {
                brightness: Some(ImagingFloatRange {
                    min: 1.0,
                    max: 99.0,
                }),
                ir_cut_filter: vec![IrCutFilterMode::Auto, IrCutFilterMode::Off],
                autofocus: vec![AutoFocusMode::Auto, AutoFocusMode::Manual],
                ..Default::default()
            },
        });
        camera.wiper_active = Some(false);
        camera.media_version = onvif::MediaVersion::Two;
        camera.endpoints.search =
            Some(Url::parse("http://10.0.0.20/onvif/search").expect("search endpoint"));
        camera.endpoints.replay =
            Some(Url::parse("http://10.0.0.20/onvif/replay").expect("replay endpoint"));
        camera.recording_inventory = onvif::RecordingInventory {
            recordings: vec![onvif::Recording {
                token: "front-archive".into(),
                name: Some("Front archive".into()),
                status: Some(onvif::RecordingStatus::Recording),
                tracks: vec![onvif::RecordingTrack {
                    token: "video".into(),
                    kind: Some(onvif::RecordingTrackType::Video),
                    description: Some("Main stream".into()),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            search_complete: true,
        };

        let presented = details("onvif:front".into(), &camera, true);
        assert_eq!(
            presented.media_service_version,
            OnvifMediaServiceVersion::Media2
        );
        let info = presented.imaging.expect("imaging details");
        assert_eq!(
            info.brightness,
            Some(OnvifImagingRange {
                value: 42.0,
                minimum: 1.0,
                maximum: 99.0,
            })
        );
        assert_eq!(
            info.infrared_modes,
            [OnvifInfraredMode::Auto, OnvifInfraredMode::Night]
        );
        assert!(info.autofocus_supported);
        assert_eq!(info.wiper_active, Some(false));
        assert_eq!(info.contrast, None);
        assert!(presented.recording_supported);
        assert!(presented.recording_search_supported);
        assert!(presented.recording_search_complete);
        assert!(presented.replay_supported);
        assert_eq!(presented.recordings[0].name, "Front archive");
        assert_eq!(presented.recordings[0].id.len(), 24);
        assert!(!presented.recordings[0].id.contains("archive"));
        assert_eq!(
            presented.recordings[0].status,
            Some(OnvifRecordingStatus::Recording)
        );
        assert_eq!(
            presented.recordings[0].tracks[0].kind,
            Some(OnvifRecordingTrackType::Video)
        );
    }
}
