use std::collections::HashMap;

use super::super::ObservedCapability;
use super::value::{MqttValueType, kind_value_type, state_boolean, state_value};
use crate::domain::{CapabilityKind, CapabilityValue};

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
    pub(super) value_field: Option<String>,
    pub(super) payload_on: String,
    pub(super) payload_off: String,
    pub(super) numeric_multiplier: f64,
    pub(super) command_payload: Option<String>,
    pub(super) command_topics: HashMap<String, String>,
    pub(super) command_payloads: HashMap<String, String>,
    pub(super) segment_ids: HashMap<String, String>,
    pub(super) payload_available: String,
    pub(super) payload_not_available: String,
}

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
            .collect::<HashMap<_, _>>();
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
        let value = self.decode_value(raw)?;
        Some(ObservedCapability {
            name: None,
            kind: self.kind.clone(),
            value,
            unit: self.unit.clone(),
            writable: self.writable(),
            options: self.options.clone(),
        })
    }

    fn decode_value(&self, raw: serde_json::Value) -> Option<CapabilityValue> {
        Some(match kind_value_type(&self.kind) {
            MqttValueType::Auto => decode_auto(raw),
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
                return self.numeric_command_payload(*value);
            }
            CapabilityValue::Text(value) => self.command_payloads.get(value).unwrap_or(value),
            CapabilityValue::TextList(values) => return self.segment_command_payload(values),
            _ => return None,
        };
        Some(text.as_bytes().to_vec())
    }

    fn numeric_command_payload(&self, value: f64) -> Option<Vec<u8>> {
        let raw = value / self.numeric_multiplier;
        let raw = if self.numeric_multiplier == 1.0 {
            raw
        } else {
            raw.round()
        };
        Some(raw.to_string().into_bytes())
    }

    fn segment_command_payload(&self, values: &[String]) -> Option<Vec<u8>> {
        let segment_ids = values
            .iter()
            .map(|value| {
                self.segment_ids
                    .get(value)
                    .cloned()
                    .or_else(|| self.segment_ids.is_empty().then(|| value.clone()))
            })
            .collect::<Option<Vec<_>>>()?;
        serde_json::to_vec(&segment_ids).ok()
    }
}

fn decode_auto(raw: serde_json::Value) -> CapabilityValue {
    match raw {
        serde_json::Value::Bool(value) => CapabilityValue::Boolean(value),
        serde_json::Value::Number(value) => value.as_f64().map_or_else(
            || CapabilityValue::Text(value.to_string()),
            CapabilityValue::Number,
        ),
        serde_json::Value::String(value) => value
            .parse::<f64>()
            .map(CapabilityValue::Number)
            .unwrap_or(CapabilityValue::Text(value)),
        serde_json::Value::Array(values) if values.iter().all(serde_json::Value::is_string) => {
            CapabilityValue::TextList(
                values
                    .into_iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect(),
            )
        }
        value => CapabilityValue::Text(value.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(kind: CapabilityKind) -> MqttDiscoveryEntity {
        MqttDiscoveryEntity {
            address: "mqtt:test".into(),
            name: "Test".into(),
            state_topic: Some("test/state".into()),
            metadata_topic: None,
            command_topic: Some("test/set".into()),
            availability_topic: Some("test/availability".into()),
            kind,
            unit: None,
            options: vec![],
            value_field: None,
            payload_on: "ON".into(),
            payload_off: "OFF".into(),
            numeric_multiplier: 1.0,
            command_payload: None,
            command_topics: HashMap::new(),
            command_payloads: HashMap::new(),
            segment_ids: HashMap::new(),
            payload_available: "online".into(),
            payload_not_available: "offline".into(),
        }
    }

    #[test]
    fn decodes_state_and_encodes_commands() {
        let entity = entity(CapabilityKind::Switch);
        assert_eq!(
            entity.observation(b"ON").map(|state| state.value),
            Some(CapabilityValue::Boolean(true))
        );
        assert_eq!(
            entity.command_payload(&CapabilityValue::Boolean(false)),
            Some(b"OFF".to_vec())
        );
    }

    #[test]
    fn decodes_availability() {
        let entity = entity(CapabilityKind::Switch);
        assert_eq!(entity.availability(b"online"), Some(true));
        assert_eq!(entity.availability(b"offline"), Some(false));
        assert_eq!(entity.availability(b"unknown"), None);
    }
}
