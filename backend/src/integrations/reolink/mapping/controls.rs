use serde_json::{Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{command_value, text};

pub(super) fn add_ptz_observation(state: &[Value], observations: &mut Vec<ObservedCapability>) {
    let Some(presets) = command_value(state, "GetPtzPreset")
        .and_then(|value| value.get("PtzPreset"))
        .and_then(Value::as_array)
    else {
        return;
    };
    let options = presets
        .iter()
        .filter(|preset| preset.get("enable").and_then(Value::as_i64) == Some(1))
        .filter_map(|preset| text(preset.get("name")))
        .collect::<Vec<_>>();
    if !options.is_empty() {
        observations.push(ObservedCapability {
            name: Some("PTZ preset".into()),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text("idle".into()),
            unit: None,
            writable: true,
            options,
        });
    }
}

pub fn command(
    channel: u8,
    kind: &CapabilityKind,
    name: &str,
    value: &CapabilityValue,
    presets: &[String],
) -> Option<Value> {
    match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(on))
            if name.eq_ignore_ascii_case("Floodlight") =>
        {
            Some(
                json!({"cmd":"SetWhiteLed","param":{"WhiteLed":{"channel":channel,"state":u8::from(*on)}}}),
            )
        }
        (CapabilityKind::Brightness, CapabilityValue::Number(level))
            if name.eq_ignore_ascii_case("Floodlight brightness") =>
        {
            Some(
                json!({"cmd":"SetWhiteLed","param":{"WhiteLed":{"channel":channel,"bright":level.clamp(0.0,100.0).round() as u8}}}),
            )
        }
        (CapabilityKind::Siren, CapabilityValue::Boolean(on)) => Some(
            json!({"cmd":"SetAudioAlarmV20","param":{"Audio":{"enable":u8::from(*on),"schedule":{"channel":channel}}}}),
        ),
        (CapabilityKind::ButtonEvent, CapabilityValue::Text(_)) => {
            let _ = presets;
            None
        }
        _ => None,
    }
}

pub(in crate::integrations::reolink) fn ptz_command(
    channel: u8,
    response: &[Value],
    requested: &str,
) -> Option<Value> {
    let preset = command_value(response, "GetPtzPreset")
        .and_then(|value| value.get("PtzPreset"))
        .and_then(Value::as_array)?
        .iter()
        .find(|preset| {
            preset.get("enable").and_then(Value::as_i64) == Some(1)
                && text(preset.get("name")).as_deref() == Some(requested)
        })?;
    let id = preset.get("id").and_then(Value::as_u64)?;
    Some(json!({"cmd":"PtzCtrl","action":0,"param":{"channel":channel,"op":"ToPos","id":id}}))
}
