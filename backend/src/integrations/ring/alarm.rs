use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{DeviceSnapshot, RingError};

const FAMILIES: &[&str] = &[
    "base_stations",
    "alarm_devices",
    "security_devices",
    "beams_bridges",
    "beams",
];

pub(super) fn map_devices(
    account: &Value,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), RingError> {
    for family in FAMILIES {
        for value in account
            .get(*family)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if output.len() >= 256 {
                return Err(RingError::InvalidResponse("too many devices".into()));
            }
            if let Some(snapshot) = snapshot(family, value) {
                output.push(snapshot);
            }
        }
    }
    Ok(())
}

fn snapshot(family: &str, value: &Value) -> Option<DeviceSnapshot> {
    let id = identifier(value.get("id").or_else(|| value.get("device_id")))?;
    let kind = text(value.get("kind").or_else(|| value.get("device_type")))
        .unwrap_or_else(|| "alarm_device".into());
    let name = text(value.get("description").or_else(|| value.get("name")))
        .unwrap_or_else(|| "Ring security device".into());
    let online = online(value);
    Some(DeviceSnapshot {
        id,
        name,
        model: kind.replace('_', " "),
        family: family.into(),
        kind,
        location_id: identifier(value.get("location_id")),
        firmware: text(value.get("firmware_version")),
        online,
        camera: false,
        has_recordings: false,
        has_speaker: false,
        observations: observations(value, online),
    })
}

fn observations(value: &Value, online: bool) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Cloud connectivity",
        CapabilityKind::Connectivity,
        online,
    )];
    map_battery(value, &mut output);
    for (keys, name, kind) in [
        (&["faulted", "open"][..], "Contact", CapabilityKind::Contact),
        (
            &["motion", "motion_detected"],
            "Motion",
            CapabilityKind::Motion,
        ),
        (
            &["water", "flood", "wet"],
            "Water detected",
            CapabilityKind::MoistureDetected,
        ),
        (&["smoke", "smoke_detected"], "Smoke", CapabilityKind::Smoke),
        (
            &["co", "co_detected", "carbon_monoxide"],
            "Carbon monoxide",
            CapabilityKind::CarbonMonoxide,
        ),
        (&["tamper", "tampered"], "Tamper", CapabilityKind::Tamper),
    ] {
        map_boolean(value, keys, name, kind, &mut output);
    }
    if let Some(state) = text(value.get("mode").or_else(|| value.get("alarm_mode"))) {
        output.push(text_value("Alarm state", CapabilityKind::AlarmState, state));
    }
    if let Some(active) = boolean_value(value.get("siren").or_else(|| value.get("siren_on"))) {
        output.push(boolean("Siren", CapabilityKind::Siren, active));
    }
    if let Some(temperature) = number(value.get("temperature")) {
        output.push(numeric(
            "Temperature",
            CapabilityKind::Temperature,
            temperature,
            Some("°C"),
        ));
    }
    output
}

fn map_battery(value: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(level) = ["battery_life", "battery_percentage", "battery_level"]
        .into_iter()
        .find_map(|key| number(value.get(key)))
    {
        output.push(numeric(
            "Battery",
            CapabilityKind::Battery,
            level.clamp(0.0, 100.0),
            Some("%"),
        ));
    }
}

fn map_boolean(
    value: &Value,
    keys: &[&str],
    name: &str,
    kind: CapabilityKind,
    output: &mut Vec<ObservedCapability>,
) {
    if let Some(state) = keys.iter().find_map(|key| boolean_value(value.get(*key))) {
        output.push(boolean(name, kind, state));
    }
}

fn online(value: &Value) -> bool {
    if let Some(value) = boolean_value(value.get("online")) {
        return value;
    }
    !matches!(
        text(
            value
                .pointer("/alerts/connection")
                .or_else(|| value.get("status"))
        )
        .as_deref(),
        Some("offline" | "unavailable" | "disconnected")
    )
}

fn identifier(value: Option<&Value>) -> Option<String> {
    value
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_u64().map(|id| id.to_string()))
        })
        .filter(|value| !value.is_empty() && value.len() <= 100)
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 256)
        .map(str::to_owned)
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
}

fn boolean_value(value: Option<&Value>) -> Option<bool> {
    value.and_then(|value| {
        value
            .as_bool()
            .or_else(|| match value.as_str()?.to_ascii_lowercase().as_str() {
                "true" | "on" | "open" | "detected" | "active" | "faulted" => Some(true),
                "false" | "off" | "closed" | "clear" | "inactive" | "ok" => Some(false),
                _ => None,
            })
    })
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

fn numeric(name: &str, kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable: false,
        options: vec![],
    }
}

fn text_value(name: &str, kind: CapabilityKind, value: String) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_only_observed_alarm_sensor_state() {
        let mut output = vec![];
        map_devices(
            &json!({"alarm_devices":[{"id":"contact-1","name":"Back door","device_type":"contact_sensor","online":true,"faulted":true,"tamper":false,"battery_percentage":81}]}),
            &mut output,
        )
        .unwrap();
        assert_eq!(output.len(), 1);
        assert!(
            output[0]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Contact
                    && item.value == CapabilityValue::Boolean(true))
        );
        assert!(
            !output[0]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Siren)
        );
    }
}
