use super::camera;
use crate::{
    AppState,
    activity_runtime::record_activity,
    domain::RealtimeEvent,
    integrations::onvif,
    onvif_models::{OnvifImagingInput, OnvifInfraredMode},
};
use axum::http::StatusCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ControlError {
    #[error("ONVIF camera was not found")]
    NotFound,
    #[error("{0}")]
    Unsupported(&'static str),
    #[error("{0}")]
    Invalid(&'static str),
    #[error("ONVIF camera rejected the control: {0}")]
    Transport(#[from] anyhow::Error),
}

impl ControlError {
    pub(crate) fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Unsupported(_) => StatusCode::METHOD_NOT_ALLOWED,
            Self::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Transport(_) => StatusCode::BAD_GATEWAY,
        }
    }
}

pub(crate) async fn apply(
    state: &AppState,
    camera_id: &str,
    input: OnvifImagingInput,
) -> Result<(), ControlError> {
    let runtime = state
        .onvif
        .camera(camera_id)
        .await
        .ok_or(ControlError::NotFound)?;
    let description = control_description(input);
    let (imaging, wiper_active) = match input {
        OnvifImagingInput::Wiper { enabled } => {
            apply_wiper(&runtime, enabled).await?;
            (None, Some(enabled))
        }
        input => {
            let setting = imaging_setting(&runtime, input)?;
            let endpoint = runtime
                .endpoints
                .imaging
                .as_ref()
                .ok_or(ControlError::Unsupported(
                    "Camera does not expose ONVIF imaging control",
                ))?;
            let source_token =
                runtime
                    .profile
                    .video_source_token
                    .as_deref()
                    .ok_or(ControlError::Unsupported(
                        "Selected profile has no video source",
                    ))?;
            onvif::set_imaging(&runtime.client, endpoint, source_token, setting).await?;
            let refreshed = match onvif::imaging_snapshot(&runtime.client, endpoint, source_token)
                .await
            {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    tracing::warn!(camera = %camera_id, %error, "ONVIF imaging refresh failed after command");
                    locally_applied(runtime.imaging.clone(), setting)?
                }
            };
            (Some(refreshed), None)
        }
    };
    let runtime = state
        .onvif
        .update_controls(camera_id, imaging, wiper_active)
        .await
        .ok_or(ControlError::NotFound)?;
    camera::ingest(state, &runtime).await;
    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    record_activity(
        state,
        "camera",
        format!("{} updated", runtime.config.name),
        format!("{description} was changed through the local ONVIF service."),
        "Camera control changed".into(),
    )
    .await;
    Ok(())
}

async fn apply_wiper(
    camera: &crate::onvif_state::OnvifRuntimeCamera,
    enabled: bool,
) -> Result<(), ControlError> {
    let endpoint = camera
        .endpoints
        .ptz
        .as_ref()
        .ok_or(ControlError::Unsupported(
            "Camera does not expose PTZ auxiliary controls",
        ))?;
    let wanted = if enabled {
        "tt:wiper|on"
    } else {
        "tt:wiper|off"
    };
    let command = camera
        .auxiliary_commands
        .iter()
        .find(|command| command.eq_ignore_ascii_case(wanted))
        .ok_or(ControlError::Unsupported(
            "Camera does not advertise a lens wiper",
        ))?;
    onvif::send_auxiliary_command(&camera.client, endpoint, &camera.profile.token, command).await?;
    Ok(())
}

fn imaging_setting(
    camera: &crate::onvif_state::OnvifRuntimeCamera,
    input: OnvifImagingInput,
) -> Result<onvif::ImagingSetting, ControlError> {
    let imaging = camera.imaging.as_ref().ok_or(ControlError::Unsupported(
        "Camera did not report imaging settings",
    ))?;
    let bounded = |value: f32, range: Option<onvif::ImagingFloatRange>| {
        let range = range.ok_or(ControlError::Unsupported(
            "Camera did not advertise that imaging range",
        ))?;
        (value.is_finite() && (range.min..=range.max).contains(&value))
            .then_some(value)
            .ok_or(ControlError::Invalid(
                "Imaging value is outside the camera's advertised range",
            ))
    };
    Ok(match input {
        OnvifImagingInput::Brightness { value } => {
            onvif::ImagingSetting::Brightness(bounded(value, imaging.options.brightness)?)
        }
        OnvifImagingInput::ColorSaturation { value } => onvif::ImagingSetting::ColorSaturation(
            bounded(value, imaging.options.color_saturation)?,
        ),
        OnvifImagingInput::Contrast { value } => {
            onvif::ImagingSetting::Contrast(bounded(value, imaging.options.contrast)?)
        }
        OnvifImagingInput::Sharpness { value } => {
            onvif::ImagingSetting::Sharpness(bounded(value, imaging.options.sharpness)?)
        }
        OnvifImagingInput::InfraredMode { mode } => {
            let mode = protocol_ir_mode(mode);
            if !imaging.options.ir_cut_filter.contains(&mode) {
                return Err(ControlError::Unsupported(
                    "Camera did not advertise that infrared mode",
                ));
            }
            onvif::ImagingSetting::IrCutFilter(mode)
        }
        OnvifImagingInput::Autofocus { enabled } => {
            let mode = if enabled {
                onvif::AutoFocusMode::Auto
            } else {
                onvif::AutoFocusMode::Manual
            };
            if !imaging.options.autofocus.contains(&mode) {
                return Err(ControlError::Unsupported(
                    "Camera did not advertise that focus mode",
                ));
            }
            onvif::ImagingSetting::Autofocus(mode)
        }
        OnvifImagingInput::Wiper { .. } => {
            return Err(ControlError::Invalid("Wiper is not an imaging setting"));
        }
    })
}

fn locally_applied(
    snapshot: Option<onvif::ImagingSnapshot>,
    setting: onvif::ImagingSetting,
) -> Result<onvif::ImagingSnapshot, ControlError> {
    let mut snapshot = snapshot.ok_or(ControlError::Unsupported(
        "Camera imaging state is unavailable",
    ))?;
    match setting {
        onvif::ImagingSetting::Brightness(value) => snapshot.settings.brightness = Some(value),
        onvif::ImagingSetting::ColorSaturation(value) => {
            snapshot.settings.color_saturation = Some(value)
        }
        onvif::ImagingSetting::Contrast(value) => snapshot.settings.contrast = Some(value),
        onvif::ImagingSetting::Sharpness(value) => snapshot.settings.sharpness = Some(value),
        onvif::ImagingSetting::IrCutFilter(mode) => snapshot.settings.ir_cut_filter = Some(mode),
        onvif::ImagingSetting::Autofocus(mode) => snapshot.settings.autofocus = Some(mode),
    }
    Ok(snapshot)
}

fn protocol_ir_mode(mode: OnvifInfraredMode) -> onvif::IrCutFilterMode {
    match mode {
        OnvifInfraredMode::Auto => onvif::IrCutFilterMode::Auto,
        OnvifInfraredMode::Day => onvif::IrCutFilterMode::On,
        OnvifInfraredMode::Night => onvif::IrCutFilterMode::Off,
    }
}

fn control_description(input: OnvifImagingInput) -> &'static str {
    match input {
        OnvifImagingInput::Brightness { .. } => "Brightness",
        OnvifImagingInput::ColorSaturation { .. } => "Colour saturation",
        OnvifImagingInput::Contrast { .. } => "Contrast",
        OnvifImagingInput::Sharpness { .. } => "Sharpness",
        OnvifImagingInput::InfraredMode { .. } => "Infrared mode",
        OnvifImagingInput::Autofocus { .. } => "Autofocus",
        OnvifImagingInput::Wiper { .. } => "Lens wiper",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infrared_user_modes_map_to_unambiguous_filter_states() {
        assert_eq!(
            protocol_ir_mode(OnvifInfraredMode::Day),
            onvif::IrCutFilterMode::On
        );
        assert_eq!(
            protocol_ir_mode(OnvifInfraredMode::Night),
            onvif::IrCutFilterMode::Off
        );
    }

    #[test]
    fn local_fallback_changes_only_the_requested_setting() {
        let snapshot = onvif::ImagingSnapshot {
            settings: onvif::ImagingSettings {
                brightness: Some(25.0),
                contrast: Some(50.0),
                ..Default::default()
            },
            ..Default::default()
        };
        let updated = locally_applied(Some(snapshot), onvif::ImagingSetting::Brightness(30.0))
            .expect("updated");
        assert_eq!(updated.settings.brightness, Some(30.0));
        assert_eq!(updated.settings.contrast, Some(50.0));
    }
}
