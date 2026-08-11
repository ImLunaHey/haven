use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::{ObservedCapability, onvif},
    onvif_state::OnvifRuntimeCamera,
};

pub(super) fn observations(camera: &OnvifRuntimeCamera) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(CapabilityKind::Connectivity, true, false)];
    if camera.stream_uri.is_some() {
        output.push(text(
            CapabilityKind::CameraStream,
            format!("/api/cameras/{}/stream", camera.id),
            false,
        ));
    }
    if camera.snapshot_uri.is_some() {
        output.push(text(
            CapabilityKind::Snapshot,
            format!("/api/cameras/{}/snapshot", camera.id),
            false,
        ));
    }
    if camera.config.events_enabled && camera.endpoints.events.is_some() {
        output.push(named_boolean(
            "Camera motion",
            CapabilityKind::Motion,
            false,
            false,
        ));
    }
    if let Some(imaging) = &camera.imaging {
        output.extend(imaging_observations(imaging));
    }
    if let Some(active) = camera.wiper_active {
        output.push(named_boolean(
            "Lens wiper",
            CapabilityKind::CameraWiper,
            active,
            true,
        ));
    }
    output
}

pub(super) fn supports_wiper(commands: &[String]) -> bool {
    ["tt:wiper|on", "tt:wiper|off"].into_iter().all(|wanted| {
        commands
            .iter()
            .any(|command| command.eq_ignore_ascii_case(wanted))
    })
}

fn imaging_observations(imaging: &onvif::ImagingSnapshot) -> Vec<ObservedCapability> {
    let mut output = Vec::new();
    push_number(
        &mut output,
        "Camera brightness",
        CapabilityKind::CameraBrightness,
        imaging.settings.brightness,
        imaging.options.brightness.is_some(),
    );
    push_number(
        &mut output,
        "Camera contrast",
        CapabilityKind::CameraContrast,
        imaging.settings.contrast,
        imaging.options.contrast.is_some(),
    );
    push_number(
        &mut output,
        "Camera colour saturation",
        CapabilityKind::CameraColorSaturation,
        imaging.settings.color_saturation,
        imaging.options.color_saturation.is_some(),
    );
    push_number(
        &mut output,
        "Camera sharpness",
        CapabilityKind::CameraSharpness,
        imaging.settings.sharpness,
        imaging.options.sharpness.is_some(),
    );
    if let Some(mode) = imaging.settings.ir_cut_filter {
        output.push(ObservedCapability {
            name: Some("Infrared mode".into()),
            kind: CapabilityKind::CameraInfraredMode,
            value: CapabilityValue::Text(ir_mode(mode).into()),
            unit: None,
            writable: !imaging.options.ir_cut_filter.is_empty(),
            options: imaging
                .options
                .ir_cut_filter
                .iter()
                .copied()
                .map(ir_mode)
                .map(str::to_owned)
                .collect(),
        });
    }
    if let Some(mode) = imaging.settings.autofocus {
        output.push(named_boolean(
            "Autofocus",
            CapabilityKind::CameraAutofocus,
            mode == onvif::AutoFocusMode::Auto,
            imaging.options.autofocus.len() > 1,
        ));
    }
    output
}

fn push_number(
    output: &mut Vec<ObservedCapability>,
    name: &str,
    kind: CapabilityKind,
    value: Option<f32>,
    writable: bool,
) {
    if let Some(value) = value {
        output.push(ObservedCapability {
            name: Some(name.into()),
            kind,
            value: CapabilityValue::Number(f64::from(value)),
            unit: None,
            writable,
            options: vec![],
        });
    }
}

fn boolean(kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}

fn named_boolean(
    name: &str,
    kind: CapabilityKind,
    value: bool,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        ..boolean(kind, value, writable)
    }
}

fn text(kind: CapabilityKind, value: String, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Text(value),
        unit: None,
        writable,
        options: vec![],
    }
}

fn ir_mode(mode: onvif::IrCutFilterMode) -> &'static str {
    match mode {
        onvif::IrCutFilterMode::Auto => "auto",
        onvif::IrCutFilterMode::On => "day",
        onvif::IrCutFilterMode::Off => "night",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_imaging_state_into_typed_automation_capabilities() {
        let imaging = onvif::ImagingSnapshot {
            settings: onvif::ImagingSettings {
                brightness: Some(42.0),
                contrast: Some(21.0),
                color_saturation: Some(55.0),
                sharpness: Some(8.0),
                ir_cut_filter: Some(onvif::IrCutFilterMode::Auto),
                autofocus: Some(onvif::AutoFocusMode::Manual),
            },
            options: onvif::ImagingOptions {
                brightness: Some(onvif::ImagingFloatRange {
                    min: 0.0,
                    max: 100.0,
                }),
                autofocus: vec![onvif::AutoFocusMode::Auto, onvif::AutoFocusMode::Manual],
                ..Default::default()
            },
        };
        let capabilities = imaging_observations(&imaging);
        assert_eq!(capabilities.len(), 6);
        assert!(capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::CameraBrightness
                && capability.value == CapabilityValue::Number(42.0)
                && capability.writable
        }));
        assert!(capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::CameraContrast && !capability.writable
        }));
    }

    #[test]
    fn exposes_a_wiper_only_when_both_commands_are_advertised() {
        assert!(supports_wiper(&[
            "tt:Wiper|On".into(),
            "tt:Wiper|Off".into()
        ]));
        assert!(!supports_wiper(&["tt:Wiper|On".into()]));
    }
}
