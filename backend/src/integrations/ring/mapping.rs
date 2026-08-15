use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{RingError, alarm};

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub name: String,
    pub model: String,
    pub family: String,
    pub kind: String,
    pub location_id: Option<String>,
    pub firmware: Option<String>,
    pub online: bool,
    pub camera: bool,
    pub has_recordings: bool,
    pub has_speaker: bool,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Light(bool),
    Siren(bool),
    MotionDetection(bool),
    Volume(u8),
    ChimeSound(String),
    Unlock,
}

pub fn device_address(id: &str) -> String {
    format!("ring:{id}")
}

pub fn camera_address(id: &str) -> String {
    device_address(id)
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    device.observations.clone()
}

pub fn map_account(devices: &Value, dings: &Value) -> Result<Vec<DeviceSnapshot>, RingError> {
    let active = dings
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|ding| {
                    Some((identifier(ding.get("doorbot_id"))?, text(ding.get("kind"))?))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut output = Vec::new();
    for family in [
        "doorbots",
        "authorized_doorbots",
        "stickup_cams",
        "chimes",
        "other",
    ] {
        for value in devices
            .get(family)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if output.len() >= 256 {
                return Err(RingError::InvalidResponse("too many devices".into()));
            }
            let Some(id) = identifier(value.get("id")) else {
                continue;
            };
            let name = text(value.get("description")).unwrap_or_else(|| "Ring device".into());
            let kind = text(value.get("kind")).unwrap_or_else(|| "unknown".into());
            let camera = matches!(family, "doorbots" | "authorized_doorbots" | "stickup_cams");
            let connection = text(value.pointer("/alerts/connection"));
            let online = !matches!(connection.as_deref(), Some("offline" | "unavailable"));
            let mut observations = vec![boolean(
                "Cloud connectivity",
                CapabilityKind::Connectivity,
                online,
                false,
            )];
            if let Some(battery) = number(value.get("battery_life")) {
                observations.push(numeric(
                    "Battery",
                    CapabilityKind::Battery,
                    battery,
                    Some("%"),
                    false,
                ));
            }
            if let Some(battery) = number(value.get("battery_life_2")) {
                observations.push(numeric(
                    "Secondary battery",
                    CapabilityKind::Battery,
                    battery,
                    Some("%"),
                    false,
                ));
            }
            if let Some(signal) =
                number(value.pointer("/health/rssi").or_else(|| value.get("rssi")))
            {
                observations.push(numeric(
                    "Signal",
                    CapabilityKind::SignalStrength,
                    signal,
                    Some("dBm"),
                    false,
                ));
            }
            let device_dings = active.iter().filter(|(device_id, _)| device_id == &id);
            let active_motion = device_dings.clone().any(|(_, kind)| kind == "motion");
            let active_ring = device_dings.clone().any(|(_, kind)| kind == "ding");
            if camera {
                observations.push(boolean(
                    "Motion",
                    CapabilityKind::Motion,
                    active_motion,
                    false,
                ));
                observations.push(boolean(
                    "Doorbell",
                    CapabilityKind::ButtonEvent,
                    active_ring,
                    false,
                ));
                observations.push(text_value(
                    "Camera",
                    CapabilityKind::CameraStream,
                    "snapshot",
                    false,
                    vec![],
                ));
            }
            if value.get("led_status").is_some() {
                let on = text(value.get("led_status")).is_some_and(|state| state == "on");
                observations.push(boolean("Light", CapabilityKind::Switch, on, true));
            }
            if value.get("siren_status").is_some() {
                let on = value
                    .pointer("/siren_status/seconds_remaining")
                    .and_then(Value::as_i64)
                    .is_some_and(|seconds| seconds > 0)
                    || text(value.get("siren_status")).is_some_and(|state| state != "off");
                observations.push(boolean("Siren", CapabilityKind::Siren, on, true));
            }
            if let Some(enabled) = value
                .pointer("/settings/motion_detection_enabled")
                .and_then(Value::as_bool)
            {
                observations.push(boolean(
                    "Motion detection",
                    CapabilityKind::GenericBoolean,
                    enabled,
                    true,
                ));
            }
            let volume = if family == "chimes" {
                number(value.pointer("/settings/volume"))
            } else {
                number(value.pointer("/settings/doorbell_volume"))
            };
            if let Some(volume) = volume {
                let maximum = if family == "other" { 8.0 } else { 11.0 };
                observations.push(numeric(
                    "Volume",
                    CapabilityKind::Volume,
                    (volume * 100.0 / maximum).clamp(0.0, 100.0),
                    Some("%"),
                    true,
                ));
            }
            if family == "chimes" {
                observations.push(text_value(
                    "Test sound",
                    CapabilityKind::ButtonEvent,
                    "idle",
                    true,
                    vec!["ding".into(), "motion".into()],
                ));
            }
            if family == "other" && kind.starts_with("intercom_") {
                observations.push(text_value(
                    "Door control",
                    CapabilityKind::ButtonEvent,
                    "idle",
                    true,
                    vec!["unlock".into()],
                ));
            }
            output.push(DeviceSnapshot {
                id,
                name,
                model: kind.replace('_', " "),
                family: family.into(),
                kind,
                location_id: identifier(value.get("location_id")),
                firmware: text(value.get("firmware_version")),
                online,
                camera,
                has_recordings: value
                    .pointer("/features/show_recordings")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                has_speaker: family != "chimes",
                observations,
            });
        }
    }
    alarm::map_devices(devices, &mut output)?;
    output.sort_by(|left, right| left.id.cmp(&right.id));
    output.dedup_by(|left, right| left.id == right.id);
    Ok(output)
}

pub fn command(
    family: &str,
    kind: &CapabilityKind,
    name: &str,
    value: &CapabilityValue,
) -> Option<Command> {
    match (kind, name, value) {
        (CapabilityKind::Switch, "Light", CapabilityValue::Boolean(value)) => {
            Some(Command::Light(*value))
        }
        (CapabilityKind::Siren, _, CapabilityValue::Boolean(value)) => Some(Command::Siren(*value)),
        (CapabilityKind::GenericBoolean, "Motion detection", CapabilityValue::Boolean(value)) => {
            Some(Command::MotionDetection(*value))
        }
        (CapabilityKind::Volume, _, CapabilityValue::Number(value)) => {
            Some(Command::Volume(value.clamp(0.0, 100.0).round() as u8))
        }
        (CapabilityKind::ButtonEvent, "Test sound", CapabilityValue::Text(value))
            if family == "chimes" && matches!(value.as_str(), "ding" | "motion") =>
        {
            Some(Command::ChimeSound(value.clone()))
        }
        (CapabilityKind::ButtonEvent, "Door control", CapabilityValue::Text(value))
            if family == "other" && value == "unlock" =>
        {
            Some(Command::Unlock)
        }
        _ => None,
    }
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
        .filter(|value| !value.is_empty() && value.len() <= 4096)
        .map(str::to_owned)
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
}

fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}

fn numeric(
    name: &str,
    kind: CapabilityKind,
    value: f64,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    }
}

fn text_value(
    name: &str,
    kind: CapabilityKind,
    value: &str,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_advertised_capabilities_and_active_dings() {
        let devices = json!({
            "doorbots":[{"id":12,"description":"Front door","kind":"lpd_v4","battery_life":"72","led_status":"off","siren_status":{"seconds_remaining":20},"firmware_version":"1.2","settings":{"motion_detection_enabled":true,"doorbell_volume":5}}],
            "chimes":[{"id":13,"description":"Hall chime","kind":"chime_v2","settings":{"volume":3}}]
        });
        let mapped = map_account(&devices, &json!([{"doorbot_id":12,"kind":"motion"}])).unwrap();
        assert_eq!(mapped.len(), 2);
        assert!(
            mapped[0]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Motion
                    && item.value == CapabilityValue::Boolean(true))
        );
        assert!(mapped[0].observations.iter().any(|item| {
            item.kind == CapabilityKind::Siren && item.value == CapabilityValue::Boolean(true)
        }));
        let volume = mapped[0]
            .observations
            .iter()
            .find(|item| item.kind == CapabilityKind::Volume)
            .expect("volume");
        assert_eq!(volume.value, CapabilityValue::Number(5.0 * 100.0 / 11.0));
        assert_eq!(
            command(
                "doorbots",
                &CapabilityKind::Switch,
                "Light",
                &CapabilityValue::Boolean(true)
            ),
            Some(Command::Light(true))
        );
    }
}
