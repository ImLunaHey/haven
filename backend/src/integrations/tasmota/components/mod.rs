use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;

mod outputs;
mod sensors;

#[derive(Debug, Clone)]
pub struct ComponentBatch {
    pub address: String,
    pub name: String,
    pub observations: Vec<ObservedCapability>,
}

pub(super) fn map(configured_id: &str, device_name: &str, status: &Value) -> Vec<ComponentBatch> {
    let state = status.get("StatusSTS").unwrap_or(status);
    let mut batches = outputs::map(configured_id, device_name, state);
    if let Some(sensor_status) = status.get("StatusSNS").or_else(|| status.get("SENSOR")) {
        batches.extend(sensors::map(configured_id, device_name, sensor_status));
    }
    let system = system_observations(status, state);
    if !system.is_empty() {
        batches.push(ComponentBatch {
            address: super::address(configured_id, "system:0"),
            name: format!("{device_name} · System"),
            observations: system,
        });
    }
    batches
}

fn system_observations(status: &Value, state: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    if let Some(uptime) = state.get("UptimeSec").and_then(Value::as_f64) {
        values.push(observation(
            "Uptime",
            CapabilityKind::Uptime,
            CapabilityValue::Number(uptime),
            Some("s"),
            false,
        ));
    }
    let network = status.get("StatusNET").unwrap_or(&Value::Null);
    if let Some(signal) = network.get("Signal").and_then(Value::as_f64) {
        values.push(observation(
            "Signal",
            CapabilityKind::SignalStrength,
            CapabilityValue::Number(signal),
            Some("%"),
            false,
        ));
    }
    if let Some(ip) = network.get("IPAddress").and_then(Value::as_str) {
        values.push(observation(
            "IP address",
            CapabilityKind::Text,
            CapabilityValue::Text(ip.into()),
            None,
            false,
        ));
    }
    values
}

pub(super) fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: Vec::new(),
    }
}

pub(super) fn number(
    object: &Value,
    field: &str,
    name: &str,
    kind: CapabilityKind,
    unit: Option<&str>,
) -> Option<ObservedCapability> {
    Some(observation(
        name,
        kind,
        CapabilityValue::Number(object.get(field)?.as_f64()?),
        unit,
        false,
    ))
}

pub(super) fn slug(value: &str) -> String {
    let slug = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    slug.split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_full_status_into_distinct_rich_devices() {
        let status = serde_json::json!({
            "Status": {"ModuleName":"Sonoff Basic"},
            "StatusNET": {"IPAddress":"10.0.0.50","Signal":78},
            "StatusSTS": {"UptimeSec":1234,"POWER":"ON","Dimmer":65,"CT":300,"HSBColor":"120,40,65","Shutter1":{"Position":30}},
            "StatusSNS": {"ENERGY":{"Total":12.5,"Power":42,"Voltage":230.2,"Current":0.18,"Factor":0.98,"Frequency":50},"BME280":{"Temperature":22.1,"Humidity":48.0,"Pressure":1013.2}}
        });
        let batches = map("laundry", "Laundry module", &status);
        assert!(batches.iter().any(|batch| {
            batch.address.ends_with("power:0")
                && batch
                    .observations
                    .iter()
                    .any(|item| item.kind == CapabilityKind::Brightness)
        }));
        assert!(batches.iter().any(|batch| {
            batch.address.ends_with("meter:0")
                && batch
                    .observations
                    .iter()
                    .any(|item| item.kind == CapabilityKind::Energy)
        }));
        assert!(batches.iter().any(|batch| {
            batch.address.ends_with("sensor:bme280")
                && batch
                    .observations
                    .iter()
                    .any(|item| item.kind == CapabilityKind::Humidity)
        }));
        assert!(batches.iter().any(|batch| {
            batch.address.ends_with("shutter:0")
                && batch
                    .observations
                    .iter()
                    .any(|item| item.kind == CapabilityKind::CoverPosition)
        }));
    }
}
