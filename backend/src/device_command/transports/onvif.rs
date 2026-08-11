use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode,
    domain::{CapabilityKind, CapabilityValue},
    onvif_models::{OnvifImagingInput, OnvifInfraredMode},
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("onvif") {
        return Ok(false);
    }
    let Some(input) = control(&target.capability.kind, value)? else {
        return Ok(false);
    };
    let camera_id = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    crate::onvif_runtime::apply_control(state, camera_id, input)
        .await
        .map_err(|error| error.status())?;
    Ok(true)
}

fn control(
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Option<OnvifImagingInput>, StatusCode> {
    let input = match (kind, value) {
        (CapabilityKind::CameraBrightness, CapabilityValue::Number(value)) => {
            OnvifImagingInput::Brightness {
                value: imaging_number(*value)?,
            }
        }
        (CapabilityKind::CameraContrast, CapabilityValue::Number(value)) => {
            OnvifImagingInput::Contrast {
                value: imaging_number(*value)?,
            }
        }
        (CapabilityKind::CameraColorSaturation, CapabilityValue::Number(value)) => {
            OnvifImagingInput::ColorSaturation {
                value: imaging_number(*value)?,
            }
        }
        (CapabilityKind::CameraSharpness, CapabilityValue::Number(value)) => {
            OnvifImagingInput::Sharpness {
                value: imaging_number(*value)?,
            }
        }
        (CapabilityKind::CameraInfraredMode, CapabilityValue::Text(mode)) => {
            let mode = match mode.as_str() {
                "auto" => OnvifInfraredMode::Auto,
                "day" => OnvifInfraredMode::Day,
                "night" => OnvifInfraredMode::Night,
                _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
            };
            OnvifImagingInput::InfraredMode { mode }
        }
        (CapabilityKind::CameraAutofocus, CapabilityValue::Boolean(enabled)) => {
            OnvifImagingInput::Autofocus { enabled: *enabled }
        }
        (CapabilityKind::CameraWiper, CapabilityValue::Boolean(enabled)) => {
            OnvifImagingInput::Wiper { enabled: *enabled }
        }
        (
            CapabilityKind::CameraBrightness
            | CapabilityKind::CameraContrast
            | CapabilityKind::CameraColorSaturation
            | CapabilityKind::CameraSharpness
            | CapabilityKind::CameraInfraredMode
            | CapabilityKind::CameraAutofocus
            | CapabilityKind::CameraWiper,
            _,
        ) => return Err(StatusCode::UNPROCESSABLE_ENTITY),
        _ => return Ok(None),
    };
    Ok(Some(input))
}

fn imaging_number(value: f64) -> Result<f32, StatusCode> {
    let value = value as f32;
    value
        .is_finite()
        .then_some(value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_only_typed_camera_controls() {
        assert_eq!(
            control(
                &CapabilityKind::CameraInfraredMode,
                &CapabilityValue::Text("night".into())
            )
            .expect("control"),
            Some(OnvifImagingInput::InfraredMode {
                mode: OnvifInfraredMode::Night
            })
        );
        assert!(
            control(
                &CapabilityKind::CameraAutofocus,
                &CapabilityValue::Text("on".into())
            )
            .is_err()
        );
        assert_eq!(
            control(&CapabilityKind::Switch, &CapabilityValue::Boolean(true)).expect("unrelated"),
            None
        );
        assert_eq!(
            control(
                &CapabilityKind::CameraBrightness,
                &CapabilityValue::Number(42.5)
            )
            .expect("brightness"),
            Some(OnvifImagingInput::Brightness { value: 42.5 })
        );
        assert!(
            control(
                &CapabilityKind::CameraBrightness,
                &CapabilityValue::Number(f64::INFINITY)
            )
            .is_err()
        );
    }
}
