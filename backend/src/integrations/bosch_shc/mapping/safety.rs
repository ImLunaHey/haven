use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{bool_at, boolean, text, text_at};

pub(super) fn alarm(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "value").or_else(|| text_at(state, "state")) {
        let active = !matches!(value.as_str(), "ALARM_OFF" | "IDLE" | "NO_ALARM" | "OK");
        let kind = if value.contains("SMOKE") {
            CapabilityKind::Smoke
        } else {
            CapabilityKind::Safety
        };
        output.push(boolean("Alarm", kind, active, false));
    }
}

pub(super) fn siren(state: &Value, output: &mut Vec<ObservedCapability>) {
    let active = bool_at(state, "acousticAlarmOn").unwrap_or(false)
        || bool_at(state, "visualAlarmOn").unwrap_or(false);
    output.push(boolean("Siren", CapabilityKind::Siren, active, false));
    if let Some(tamper) = bool_at(state, "tamperActivated") {
        output.push(boolean("Tamper", CapabilityKind::Tamper, tamper, false));
    }
}

pub(super) fn intrusion(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = state.pointer("/armingState/state").and_then(Value::as_str) {
        let mapped = match value {
            "SYSTEM_DISARMED" => "disarmed",
            "SYSTEM_ARMED" => "armed_away",
            "SYSTEM_ARMING" => "arming",
            other => other,
        };
        output.push(text(
            "Alarm panel",
            CapabilityKind::AlarmState,
            mapped.into(),
            true,
            vec!["disarmed".into(), "armed_home".into(), "armed_away".into()],
        ));
    }
    if let Some(value) = state.pointer("/alarmState/value").and_then(Value::as_str) {
        output.push(boolean(
            "Alarm active",
            CapabilityKind::Safety,
            value != "ALARM_OFF",
            false,
        ));
    }
}

pub(super) fn water_alarm(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "state").or_else(|| text_at(state, "value")) {
        output.push(boolean(
            "Water alarm",
            CapabilityKind::MoistureDetected,
            !matches!(value.as_str(), "NO_ALARM" | "ALARM_OFF" | "IDLE"),
            false,
        ));
    }
    output.push(ObservedCapability {
        name: Some("Mute water alarm".into()),
        kind: CapabilityKind::ButtonEvent,
        value: CapabilityValue::Text("idle".into()),
        unit: None,
        writable: true,
        options: vec!["press".into()],
    });
}
