use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::{
    CapabilityKind, CapabilityValue, ProviderDeviceMetadata, valid_button_configuration,
    valid_light_matrix, valid_lighting_effect,
};

#[derive(Debug, Clone, PartialEq)]
pub enum NativeProtocol {
    Zigbee,
    Matter,
    Bluetooth,
    Mqtt,
}

#[derive(Debug, Clone)]
pub struct CapabilityObservation {
    pub protocol: NativeProtocol,
    pub address: String,
    pub endpoint: String,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub numeric_value: Option<f64>,
    pub boolean_value: Option<bool>,
    pub text_value: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredDevice {
    pub address: String,
    pub name: String,
    pub protocol: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub last_seen: DateTime<Utc>,
    pub rssi: Option<i16>,
    pub observations: Vec<ObservedCapability>,
    pub scope: DiscoveryScope,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ProviderDeviceMetadata>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryScope {
    #[default]
    Room,
    Home,
}

#[derive(Debug, Clone, Serialize)]
pub struct ObservedCapability {
    pub name: Option<String>,
    pub kind: CapabilityKind,
    pub value: CapabilityValue,
    pub unit: Option<String>,
    pub writable: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdapterObservation {
    #[serde(default)]
    pub name: Option<String>,
    pub kind: CapabilityKind,
    pub value: CapabilityValue,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub writable: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdapterEvent {
    pub adapter: String,
    pub protocol: String,
    pub address: String,
    pub name: String,
    #[serde(default)]
    pub rssi: Option<i16>,
    pub observations: Vec<AdapterObservation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdapterCommand {
    pub command_id: uuid::Uuid,
    pub adapter: String,
    pub address: String,
    pub capability: CapabilityKind,
    pub value: CapabilityValue,
    pub timestamp: DateTime<Utc>,
}

impl AdapterEvent {
    pub fn validate(&self) -> bool {
        valid_identity(self) && valid_observations(&self.observations)
    }

    pub fn into_observations(self) -> Vec<ObservedCapability> {
        self.observations
            .into_iter()
            .map(|observation| ObservedCapability {
                name: observation.name,
                kind: observation.kind,
                value: observation.value,
                unit: observation.unit,
                writable: observation.writable,
                options: observation.options,
            })
            .collect()
    }
}

fn valid_identity(event: &AdapterEvent) -> bool {
    !event.adapter.trim().is_empty()
        && event.adapter.len() <= 80
        && !event.protocol.trim().is_empty()
        && event.protocol.len() <= 40
        && !event.address.trim().is_empty()
        && event.address.len() <= 200
        && !event.name.trim().is_empty()
        && event.name.len() <= 100
}

fn valid_observations(observations: &[AdapterObservation]) -> bool {
    !observations.is_empty()
        && observations.len() <= 128
        && observations.iter().all(valid_observation)
}

fn valid_observation(observation: &AdapterObservation) -> bool {
    observation
        .name
        .as_ref()
        .is_none_or(|name| !name.trim().is_empty() && name.len() <= 80)
        && observation
            .unit
            .as_ref()
            .is_none_or(|unit| unit.len() <= 24)
        && observation.options.len() <= 128
        && observation.options.iter().all(|option| option.len() <= 100)
        && match &observation.value {
            CapabilityValue::Number(value) => value.is_finite(),
            CapabilityValue::Text(value) => value.len() <= 4096,
            CapabilityValue::TextList(values) => {
                !values.is_empty()
                    && values.len() <= 32
                    && values.iter().all(|value| value.len() <= 128)
            }
            CapabilityValue::Boolean(_) => true,
            CapabilityValue::LightColors(colors) => {
                !colors.is_empty()
                    && colors.len() <= u16::MAX as usize
                    && colors.iter().all(|color| {
                        color.hue.is_finite()
                            && (0.0..=360.0).contains(&color.hue)
                            && color.saturation.is_finite()
                            && (0.0..=100.0).contains(&color.saturation)
                            && color.brightness.is_finite()
                            && (0.0..=100.0).contains(&color.brightness)
                            && (1_500..=9_000).contains(&color.kelvin)
                    })
            }
            CapabilityValue::LightMatrix(matrix) => valid_light_matrix(matrix),
            CapabilityValue::LightingEffect(effect) => valid_lighting_effect(effect),
            CapabilityValue::ButtonConfiguration(configuration) => {
                valid_button_configuration(configuration)
            }
        }
}

pub trait IntegrationAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn protocol(&self) -> NativeProtocol;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalises_external_adapter_events() {
        let event: AdapterEvent = serde_json::from_value(serde_json::json!({
            "adapter": "modbus-local",
            "protocol": "modbus",
            "address": "10.0.0.42:1",
            "name": "Hot water cylinder",
            "observations": [
                {"kind": "temperature", "value": 54.2, "unit": "°C"},
                {"kind": "switch", "value": false, "writable": true}
            ]
        }))
        .expect("typed adapter event");

        assert!(event.validate());
        let observations = event.into_observations();
        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].value, CapabilityValue::Number(54.2));
        assert!(observations[1].writable);
    }

    #[test]
    fn rejects_unsafe_external_adapter_events() {
        let event = AdapterEvent {
            adapter: "driver".into(),
            protocol: "custom".into(),
            address: "device".into(),
            name: "Sensor".into(),
            rssi: None,
            observations: vec![AdapterObservation {
                name: None,
                kind: CapabilityKind::Temperature,
                value: CapabilityValue::Number(f64::NAN),
                unit: Some("°C".into()),
                writable: false,
                options: vec![],
            }],
        };
        assert!(!event.validate());
    }
}
