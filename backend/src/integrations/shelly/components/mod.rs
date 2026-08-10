use crate::integrations::ObservedCapability;
use serde_json::Value;

mod outputs;
mod power;
mod sensors;

#[derive(Debug, Clone)]
pub struct ComponentBatch {
    pub address: String,
    pub name: String,
    pub observations: Vec<ObservedCapability>,
}

pub(super) fn map_components(
    configured_id: &str,
    device_name: &str,
    status: &Value,
    config: &Value,
) -> Vec<ComponentBatch> {
    let Some(components) = status.as_object() else {
        return Vec::new();
    };
    components
        .iter()
        .filter_map(|(key, value)| {
            let observations = observations(key, value);
            if observations.is_empty() {
                return None;
            }
            let normalized_key = if key.contains(':') {
                key.clone()
            } else {
                format!("{key}:0")
            };
            let label = config
                .get(key)
                .and_then(|value| value.get("name"))
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| default_label(key));
            Some(ComponentBatch {
                address: super::address(configured_id, &normalized_key),
                name: format!("{device_name} · {label}"),
                observations,
            })
        })
        .collect()
}

fn observations(key: &str, status: &Value) -> Vec<ObservedCapability> {
    let component_type = key.split(':').next().unwrap_or(key);
    match component_type {
        "switch" => outputs::switch(status),
        "light" => outputs::light(status),
        "cover" => outputs::cover(status),
        "input" => sensors::input(status),
        "temperature" => sensors::temperature(status),
        "humidity" => sensors::humidity(status),
        "illuminance" => sensors::illuminance(status),
        "smoke" => sensors::alarm(status, crate::domain::CapabilityKind::Smoke),
        "flood" => sensors::alarm(status, crate::domain::CapabilityKind::MoistureDetected),
        "devicepower" => power::device_power(status),
        "pm1" | "em1" | "em" => power::meter(status),
        "sys" => sensors::system(status),
        "wifi" | "eth" => sensors::network(status),
        _ => Vec::new(),
    }
}

fn default_label(key: &str) -> String {
    let (kind, id) = key.split_once(':').unwrap_or((key, "0"));
    let kind = kind
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ");
    id.parse::<usize>()
        .map_or(kind.clone(), |index| format!("{kind} {}", index + 1))
}

pub(super) fn number(
    status: &Value,
    field: &str,
    name: &str,
    kind: crate::domain::CapabilityKind,
    unit: &str,
) -> Option<ObservedCapability> {
    Some(ObservedCapability {
        name: Some(name.into()),
        kind,
        value: crate::domain::CapabilityValue::Number(status.get(field)?.as_f64()?),
        unit: (!unit.is_empty()).then(|| unit.into()),
        writable: false,
        options: Vec::new(),
    })
}

pub(super) fn boolean(
    status: &Value,
    field: &str,
    name: &str,
    kind: crate::domain::CapabilityKind,
    writable: bool,
) -> Option<ObservedCapability> {
    Some(ObservedCapability {
        name: Some(name.into()),
        kind,
        value: crate::domain::CapabilityValue::Boolean(status.get(field)?.as_bool()?),
        unit: None,
        writable,
        options: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CapabilityKind, CapabilityValue};

    #[test]
    fn maps_multi_channel_status_to_distinct_component_devices() {
        let status = serde_json::json!({
            "switch:0": {"output": true, "apower": 42.5, "voltage": 230.1, "current": 0.19, "freq": 50.0, "aenergy": {"total": 987.2}},
            "temperature:0": {"tC": 22.4, "tF": 72.3},
            "devicepower:0": {"battery": {"V": 3.1, "percent": 82}}
        });
        let config = serde_json::json!({"switch:0": {"name": "Coffee machine"}});
        let batches = map_components("kitchen", "Kitchen Shelly", &status, &config);
        assert_eq!(batches.len(), 3);
        let switch = batches
            .iter()
            .find(|batch| batch.address.ends_with("switch:0"))
            .expect("switch");
        assert_eq!(switch.name, "Kitchen Shelly · Coffee machine");
        assert!(
            switch
                .observations
                .iter()
                .any(|observation| observation.kind == CapabilityKind::Switch
                    && observation.value == CapabilityValue::Boolean(true))
        );
        assert!(
            switch
                .observations
                .iter()
                .any(|observation| observation.kind == CapabilityKind::Energy
                    && observation.value == CapabilityValue::Number(987.2))
        );
    }
}
