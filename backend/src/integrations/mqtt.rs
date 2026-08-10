use super::ObservedCapability;
use crate::domain::{CapabilityKind, CapabilityValue};
use value::{MqttValueType, kind_value_type, state_boolean, state_value};

#[derive(Debug, Clone)]
pub struct MqttDiscoveryEntity {
    pub address: String,
    pub name: String,
    pub state_topic: Option<String>,
    pub metadata_topic: Option<String>,
    pub command_topic: Option<String>,
    pub availability_topic: Option<String>,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub options: Vec<String>,
    value_field: Option<String>,
    payload_on: String,
    payload_off: String,
    numeric_multiplier: f64,
    command_payload: Option<String>,
    command_topics: std::collections::HashMap<String, String>,
    command_payloads: std::collections::HashMap<String, String>,
    segment_ids: std::collections::HashMap<String, String>,
    payload_available: String,
    payload_not_available: String,
}

mod discovery;
pub use discovery::{mqtt_discovery_entities, mqtt_discovery_entity};
mod value;
use value::{component_kind as mqtt_component_kind, value_field as mqtt_value_field};

impl MqttDiscoveryEntity {
    pub fn segment_observation(&mut self, payload: &[u8]) -> Option<ObservedCapability> {
        if self.kind != CapabilityKind::VacuumAreas {
            return None;
        }
        let segments = serde_json::from_slice::<serde_json::Value>(payload)
            .ok()?
            .get("segments")?
            .as_object()?
            .iter()
            .filter_map(|(id, name)| {
                name.as_str()
                    .filter(|name| !name.trim().is_empty() && name.len() <= 128)
                    .map(|name| (name.to_string(), id.to_string()))
            })
            .collect::<std::collections::HashMap<_, _>>();
        if segments.is_empty() || segments.len() > 128 {
            return None;
        }
        let mut options = segments.keys().cloned().collect::<Vec<_>>();
        options.sort();
        self.options = options.clone();
        self.segment_ids = segments;
        Some(ObservedCapability {
            name: None,
            kind: CapabilityKind::VacuumAreas,
            value: CapabilityValue::TextList(vec![options[0].clone()]),
            unit: None,
            writable: self.writable(),
            options,
        })
    }

    pub fn writable(&self) -> bool {
        self.command_topic.is_some() || !self.command_topics.is_empty()
    }

    pub fn command_topic_for(&self, value: &CapabilityValue) -> Option<&str> {
        if let CapabilityValue::Text(command) = value
            && let Some(topic) = self.command_topics.get(command)
        {
            return Some(topic);
        }
        self.command_topic.as_deref()
    }

    pub fn availability(&self, payload: &[u8]) -> Option<bool> {
        let payload = std::str::from_utf8(payload).ok()?.trim();
        if payload.eq_ignore_ascii_case(&self.payload_available) {
            Some(true)
        } else if payload.eq_ignore_ascii_case(&self.payload_not_available) {
            Some(false)
        } else {
            None
        }
    }

    pub fn observation(&self, payload: &[u8]) -> Option<ObservedCapability> {
        let raw = state_value(payload, self.value_field.as_deref())?;
        let value = match kind_value_type(&self.kind) {
            MqttValueType::Auto => match raw {
                serde_json::Value::Bool(value) => CapabilityValue::Boolean(value),
                serde_json::Value::Number(value) => CapabilityValue::Number(value.as_f64()?),
                serde_json::Value::String(value) => value
                    .parse::<f64>()
                    .map(CapabilityValue::Number)
                    .unwrap_or(CapabilityValue::Text(value)),
                serde_json::Value::Array(values)
                    if values.iter().all(serde_json::Value::is_string) =>
                {
                    CapabilityValue::TextList(
                        values
                            .into_iter()
                            .filter_map(|value| value.as_str().map(str::to_owned))
                            .collect(),
                    )
                }
                value => CapabilityValue::Text(value.to_string()),
            },
            MqttValueType::Boolean => CapabilityValue::Boolean(state_boolean(
                &raw,
                &self.payload_on,
                &self.payload_off,
                &self.kind,
            )?),
            MqttValueType::Number => CapabilityValue::Number(
                match raw {
                    serde_json::Value::Number(value) => value.as_f64()?,
                    serde_json::Value::String(value) => value.parse().ok()?,
                    _ => return None,
                } * self.numeric_multiplier,
            ),
            MqttValueType::Text => CapabilityValue::Text(match raw {
                serde_json::Value::String(value) => value,
                value => value.to_string(),
            }),
        };
        Some(ObservedCapability {
            name: None,
            kind: self.kind.clone(),
            value,
            unit: self.unit.clone(),
            writable: self.writable(),
            options: self.options.clone(),
        })
    }

    pub fn command_payload(&self, value: &CapabilityValue) -> Option<Vec<u8>> {
        if let Some(payload) = &self.command_payload {
            return Some(payload.as_bytes().to_vec());
        }
        let text = match value {
            CapabilityValue::Boolean(value) => {
                if *value {
                    &self.payload_on
                } else {
                    &self.payload_off
                }
            }
            CapabilityValue::Number(value) if value.is_finite() => {
                let raw = value / self.numeric_multiplier;
                let raw = if self.numeric_multiplier == 1.0 {
                    raw
                } else {
                    raw.round()
                };
                return Some(raw.to_string().into_bytes());
            }
            CapabilityValue::Text(value) => self.command_payloads.get(value).unwrap_or(value),
            CapabilityValue::TextList(values) => {
                let segment_ids = values
                    .iter()
                    .map(|value| {
                        self.segment_ids
                            .get(value)
                            .cloned()
                            .or_else(|| self.segment_ids.is_empty().then(|| value.clone()))
                    })
                    .collect::<Option<Vec<_>>>()?;
                return serde_json::to_vec(&segment_ids).ok();
            }
            _ => return None,
        };
        Some(text.as_bytes().to_vec())
    }
}
