use crate::{
    integrations::onvif,
    onvif_models::{
        OnvifCameraDetails, OnvifImagingInfo, OnvifImagingRange, OnvifInfraredMode,
        OnvifMediaProfileInfo, OnvifMediaServiceVersion, OnvifPtzPresetInfo,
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
    }
}
