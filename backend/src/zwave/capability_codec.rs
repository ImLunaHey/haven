use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone, Deserialize)]
pub(super) struct RawValue {
    pub(super) value_id: RawValueId,
    pub(super) value: Value,
    metadata: RawMetadata,
    #[serde(default)]
    event: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct RawValueId {
    command_class: u16,
    command_class_name: Option<String>,
    pub(super) endpoint: Option<u16>,
    property: Value,
    property_name: Option<String>,
    property_key: Option<Value>,
    property_key_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawMetadata {
    #[serde(rename = "type")]
    value_type: String,
    writable: bool,
    label: Option<String>,
    description: Option<String>,
    unit: Option<String>,
    states: Option<HashMap<String, String>>,
    #[serde(default = "default_true")]
    stateful: bool,
    #[serde(default)]
    secret: bool,
}

const fn default_true() -> bool {
    true
}

pub(super) fn map_value(raw: &RawValue) -> Option<ObservedCapability> {
    if raw.metadata.secret || raw.value.is_null() {
        return None;
    }
    let description = normalized_description(raw);
    if [
        "user code",
        "credential",
        "network key",
        "device specific key",
        "dsk",
    ]
    .iter()
    .any(|sensitive| description.contains(sensitive))
    {
        return None;
    }
    let kind = classify_value(&description, raw)?;
    let value = normalize_value(&kind, &raw.value, &raw.metadata.states)?;
    let options = raw
        .metadata
        .states
        .as_ref()
        .map(|states| states.values().cloned().collect())
        .unwrap_or_default();
    Some(ObservedCapability {
        name: None,
        kind,
        value,
        unit: raw.metadata.unit.clone(),
        writable: raw.metadata.writable,
        options,
    })
}

fn classify_value(description: &str, raw: &RawValue) -> Option<CapabilityKind> {
    let unit = raw
        .metadata
        .unit
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    super::capability_classification::classify(&super::capability_classification::Input {
        description,
        unit: &unit,
        event: raw.event,
        stateful: raw.metadata.stateful,
        value_type: &raw.metadata.value_type,
        value: &raw.value,
    })
}

fn normalize_value(
    kind: &CapabilityKind,
    raw: &Value,
    states: &Option<HashMap<String, String>>,
) -> Option<CapabilityValue> {
    let boolean_kind = matches!(
        kind,
        CapabilityKind::Switch
            | CapabilityKind::Lock
            | CapabilityKind::Contact
            | CapabilityKind::Motion
            | CapabilityKind::Occupancy
            | CapabilityKind::Smoke
            | CapabilityKind::MoistureDetected
            | CapabilityKind::Tamper
            | CapabilityKind::BatteryLow
            | CapabilityKind::GenericBoolean
    );
    if boolean_kind {
        return boolean_value(raw);
    }
    if let Some(number) = raw.as_f64().filter(|number| number.is_finite()) {
        if matches!(
            kind,
            CapabilityKind::HvacMode
                | CapabilityKind::Fan
                | CapabilityKind::Text
                | CapabilityKind::ButtonEvent
        ) && let Some(label) = state_label(number, states)
        {
            return Some(CapabilityValue::Text(label));
        }
        return Some(CapabilityValue::Number(number));
    }
    if let Some(value) = raw.as_str() {
        return Some(CapabilityValue::Text(value.to_owned()));
    }
    if let Some(values) = raw
        .as_array()
        .filter(|values| values.iter().all(Value::is_string))
    {
        return Some(CapabilityValue::TextList(
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        ));
    }
    serde_json::to_string(raw).ok().map(CapabilityValue::Text)
}

fn boolean_value(raw: &Value) -> Option<CapabilityValue> {
    raw.as_bool()
        .map(CapabilityValue::Boolean)
        .or_else(|| {
            raw.as_f64()
                .map(|value| CapabilityValue::Boolean(value != 0.0))
        })
        .or_else(|| {
            raw.as_str().map(|value| {
                CapabilityValue::Boolean(matches!(
                    value.to_ascii_lowercase().as_str(),
                    "on" | "true" | "locked" | "open" | "active" | "detected"
                ))
            })
        })
}

fn state_label(number: f64, states: &Option<HashMap<String, String>>) -> Option<String> {
    let key = if number.fract() == 0.0 {
        format!("{}", number as i64)
    } else {
        number.to_string()
    };
    states.as_ref()?.get(&key).cloned()
}

fn normalized_description(raw: &RawValue) -> String {
    [
        raw.value_id.command_class_name.as_deref(),
        raw.value_id.property_name.as_deref(),
        raw.value_id.property_key_name.as_deref(),
        raw.metadata.label.as_deref(),
        raw.metadata.description.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .to_ascii_lowercase()
}

pub(super) fn capability_value_to_json(value: CapabilityValue) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

pub(super) fn target_key(address: &str, kind: &CapabilityKind) -> String {
    format!(
        "{address}:{}",
        serde_json::to_string(kind).unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn raw(description: &str, value: Value, unit: Option<&str>, writable: bool) -> RawValue {
        RawValue {
            value_id: RawValueId {
                command_class: 49,
                command_class_name: Some(description.into()),
                endpoint: Some(0),
                property: json!("value"),
                property_name: None,
                property_key: None,
                property_key_name: None,
            },
            value,
            metadata: RawMetadata {
                value_type: "number".into(),
                writable,
                label: None,
                description: None,
                unit: unit.map(str::to_owned),
                states: None,
                stateful: true,
                secret: false,
            },
            event: false,
        }
    }

    #[test]
    fn maps_common_sensor_and_actuator_values() {
        let temperature = map_value(&raw(
            "Multilevel Sensor Air temperature",
            json!(22.4),
            Some("°C"),
            false,
        ))
        .expect("temperature");
        assert_eq!(temperature.kind, CapabilityKind::Temperature);
        assert_eq!(temperature.value, CapabilityValue::Number(22.4));
        let switch = map_value(&raw("Binary Switch current value", json!(true), None, true))
            .expect("switch");
        assert_eq!(switch.kind, CapabilityKind::Switch);
        assert_eq!(switch.value, CapabilityValue::Boolean(true));
        assert!(switch.writable);
    }

    #[test]
    fn maps_safety_and_energy_values() {
        assert_eq!(
            map_value(&raw(
                "Notification Water leak detected",
                json!(1),
                None,
                false
            ))
            .expect("leak")
            .kind,
            CapabilityKind::MoistureDetected
        );
        assert_eq!(
            map_value(&raw(
                "Meter Electric energy",
                json!(4.2),
                Some("kWh"),
                false
            ))
            .expect("energy")
            .kind,
            CapabilityKind::Energy
        );
        assert_eq!(
            map_value(&raw("Meter Active power", json!(52.0), Some("W"), false))
                .expect("power")
                .kind,
            CapabilityKind::Power
        );
    }

    #[test]
    fn never_exposes_credentials_as_capabilities() {
        assert!(map_value(&raw("User Code credential", json!("1234"), None, true)).is_none());
        let mut secret = raw("Configuration", json!(1), None, true);
        secret.metadata.secret = true;
        assert!(map_value(&secret).is_none());
    }
}
