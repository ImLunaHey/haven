use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub location_id: String,
    pub name: String,
    pub model: String,
    pub raw: Value,
    pub daily_gallons: Option<f64>,
}

impl DeviceSnapshot {
    pub(super) fn from_inventory(
        location_id: &str,
        value: &Value,
        daily_gallons: Option<f64>,
    ) -> Option<Self> {
        Some(Self {
            id: value.get("id")?.as_str()?.to_owned(),
            location_id: location_id.to_owned(),
            name: value
                .get("nickname")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .unwrap_or("Flo water device")
                .to_owned(),
            model: value
                .get("deviceModel")
                .and_then(Value::as_str)
                .or_else(|| value.get("deviceType").and_then(Value::as_str))
                .unwrap_or("Flo water device")
                .to_owned(),
            raw: Value::Null,
            daily_gallons,
        })
    }

    pub(super) fn with_raw(mut self, raw: Value) -> Self {
        self.name = raw
            .get("nickname")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(&self.name)
            .to_owned();
        self.model = raw
            .get("deviceModel")
            .and_then(Value::as_str)
            .unwrap_or(&self.model)
            .to_owned();
        self.raw = raw;
        self
    }
}

pub fn device_address(id: &str) -> String {
    format!("flo:{id}")
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let online = device
        .raw
        .get("isConnected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut values = vec![observed(
        "Connected",
        CapabilityKind::Connectivity,
        CapabilityValue::Boolean(online),
        None,
        false,
        vec![],
    )];
    if !online {
        return values;
    }
    if let Some(state) = device
        .raw
        .pointer("/valve/lastKnown")
        .and_then(Value::as_str)
    {
        values.push(observed(
            "Valve",
            CapabilityKind::ValvePosition,
            CapabilityValue::Number(if state == "open" { 100.0 } else { 0.0 }),
            Some("%"),
            matches!(state, "open" | "closed"),
            vec![],
        ));
    }
    for (name, pointer, kind, unit) in [
        (
            "Flow",
            "/telemetry/current/gpm",
            CapabilityKind::VolumeFlowRate,
            Some("gal/min"),
        ),
        (
            "Pressure",
            "/telemetry/current/psi",
            CapabilityKind::Pressure,
            Some("psi"),
        ),
        (
            "Water temperature",
            "/telemetry/current/tempF",
            CapabilityKind::Temperature,
            Some("°F"),
        ),
        (
            "Humidity",
            "/telemetry/current/humidity",
            CapabilityKind::Humidity,
            Some("%"),
        ),
        (
            "Battery",
            "/battery/level",
            CapabilityKind::Battery,
            Some("%"),
        ),
    ] {
        if let Some(value) = device.raw.pointer(pointer).and_then(number) {
            values.push(observed(
                name,
                kind,
                CapabilityValue::Number(value),
                unit,
                false,
                vec![],
            ));
        }
    }
    if let Some(gallons) = device.daily_gallons {
        values.push(observed(
            "Water used today",
            CapabilityKind::VolumeStorage,
            CapabilityValue::Number(gallons),
            Some("gal"),
            false,
            vec![],
        ));
    }
    if let Some(detected) = device
        .raw
        .pointer("/fwProperties/telemetry_water")
        .and_then(Value::as_bool)
    {
        values.push(observed(
            "Water detected",
            CapabilityKind::MoistureDetected,
            CapabilityValue::Boolean(detected),
            None,
            false,
            vec![],
        ));
    }
    let pending = ["infoCount", "warningCount", "criticalCount"]
        .into_iter()
        .filter_map(|key| {
            device
                .raw
                .pointer(&format!("/notifications/pending/{key}"))
                .and_then(Value::as_u64)
        })
        .sum::<u64>();
    values.push(observed(
        "Water alert",
        CapabilityKind::Problem,
        CapabilityValue::Boolean(pending > 0),
        None,
        false,
        vec![],
    ));
    if let Some(mode) = device
        .raw
        .pointer("/systemMode/lastKnown")
        .and_then(Value::as_str)
    {
        values.push(observed(
            "Protection mode",
            CapabilityKind::Enumeration,
            CapabilityValue::Text(mode.into()),
            None,
            false,
            vec![],
        ));
    }
    values
}

pub fn command_target(
    device: &DeviceSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<bool> {
    if kind != &CapabilityKind::ValvePosition
        || device
            .raw
            .pointer("/valve/lastKnown")
            .and_then(Value::as_str)
            .is_none()
    {
        return None;
    }
    match value {
        CapabilityValue::Number(value) if *value == 0.0 => Some(false),
        CapabilityValue::Number(value) if *value == 100.0 => Some(true),
        _ => None,
    }
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}
fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snapshot(raw: Value) -> DeviceSnapshot {
        DeviceSnapshot {
            id: "98765".into(),
            location_id: "home".into(),
            name: "Shutoff".into(),
            model: "flo_device_v2".into(),
            raw,
            daily_gallons: Some(3.674),
        }
    }

    #[test]
    fn maps_shutoff_telemetry_alerts_and_usage() {
        let device = snapshot(
            json!({"isConnected":true,"valve":{"lastKnown":"open"},"systemMode":{"lastKnown":"home"},"telemetry":{"current":{"gpm":1.2,"psi":54.2,"tempF":70}},"notifications":{"pending":{"infoCount":0,"warningCount":2,"criticalCount":0}}}),
        );
        let values = observations(&device);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::ValvePosition
                    && value.value == CapabilityValue::Number(100.0)
                    && value.writable)
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Problem
                    && value.value == CapabilityValue::Boolean(true))
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::VolumeStorage
                    && value.value == CapabilityValue::Number(3.674))
        );
    }

    #[test]
    fn leak_detector_has_no_valve_command() {
        let device = snapshot(
            json!({"isConnected":true,"deviceType":"puck_oem","valve":{},"fwProperties":{"telemetry_water":true}}),
        );
        assert!(
            command_target(
                &device,
                &CapabilityKind::ValvePosition,
                &CapabilityValue::Number(0.0)
            )
            .is_none()
        );
        assert!(
            observations(&device)
                .iter()
                .any(|value| value.kind == CapabilityKind::MoistureDetected
                    && value.value == CapabilityValue::Boolean(true))
        );
    }
}
