use super::{HueSnapshot, address};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ComponentBatch {
    pub address: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<ObservedCapability>,
}

pub(super) fn map(
    bridge_id: &str,
    bridge_name: &str,
    snapshot: &HueSnapshot,
) -> Vec<ComponentBatch> {
    let mut batches = device_batches(bridge_id, snapshot);
    batches.extend(group_batches(bridge_id, snapshot));
    batches.extend(scene_batches(bridge_id, bridge_name, snapshot));
    batches
}

fn device_batches(bridge_id: &str, snapshot: &HueSnapshot) -> Vec<ComponentBatch> {
    snapshot
        .resources
        .iter()
        .filter(|resource| resource_type(resource) == Some("device"))
        .filter_map(|device| {
            let id = resource_id(device)?;
            let observations = snapshot
                .resources
                .iter()
                .filter(|resource| owner_id(resource) == Some(id))
                .flat_map(resource_observations)
                .collect::<Vec<_>>();
            if observations.is_empty() {
                return None;
            }
            Some(ComponentBatch {
                address: address(bridge_id, &format!("device:{id}")),
                name: device
                    .pointer("/metadata/name")
                    .and_then(Value::as_str)
                    .unwrap_or("Hue device")
                    .into(),
                manufacturer: device
                    .pointer("/product_data/manufacturer_name")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                model: device
                    .pointer("/product_data/model_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                observations,
            })
        })
        .collect()
}

fn group_batches(bridge_id: &str, snapshot: &HueSnapshot) -> Vec<ComponentBatch> {
    let room_names = room_names(snapshot);
    snapshot
        .resources
        .iter()
        .filter(|resource| resource_type(resource) == Some("grouped_light"))
        .map(|resource| {
            let id = resource_id(resource).unwrap_or("unknown");
            let owner = owner_id(resource).unwrap_or_default();
            ComponentBatch {
                address: address(bridge_id, &format!("group:{id}")),
                name: format!(
                    "{} lights",
                    room_names
                        .get(owner)
                        .map(String::as_str)
                        .unwrap_or("Grouped")
                ),
                manufacturer: Some("Signify".into()),
                model: Some("Hue grouped light".into()),
                observations: light_observations(resource),
            }
        })
        .collect()
}

fn scene_batches(
    bridge_id: &str,
    bridge_name: &str,
    snapshot: &HueSnapshot,
) -> Vec<ComponentBatch> {
    snapshot
        .resources
        .iter()
        .filter(|resource| resource_type(resource) == Some("scene"))
        .filter_map(|resource| {
            let id = resource_id(resource)?;
            let name = resource
                .pointer("/metadata/name")
                .and_then(Value::as_str)
                .unwrap_or("Hue scene");
            Some(ComponentBatch {
                address: address(bridge_id, &format!("scene:{id}")),
                name: format!("{bridge_name} · {name}"),
                manufacturer: Some("Signify".into()),
                model: Some("Hue scene".into()),
                observations: vec![observation(
                    "Activate",
                    CapabilityKind::ButtonEvent,
                    CapabilityValue::Text("press".into()),
                    None,
                    true,
                )],
            })
        })
        .collect()
}

fn resource_observations(resource: &Value) -> Vec<ObservedCapability> {
    match resource_type(resource) {
        Some("light") => light_observations(resource),
        Some("motion") => boolean_observation(
            resource.pointer("/motion/motion"),
            "Motion",
            CapabilityKind::Motion,
        ),
        Some("temperature") => number_observation(
            resource.pointer("/temperature/temperature"),
            "Temperature",
            CapabilityKind::Temperature,
            "°C",
        ),
        Some("light_level") => number_observation(
            resource
                .pointer("/light/light_level_report/light_level")
                .or_else(|| resource.pointer("/light_level/light_level")),
            "Illuminance",
            CapabilityKind::Illuminance,
            "lx",
        ),
        Some("device_power") => number_observation(
            resource.pointer("/power_state/battery_level"),
            "Battery",
            CapabilityKind::Battery,
            "%",
        ),
        Some("contact") => contact_observation(resource),
        Some("button") => text_observation(
            resource.pointer("/button/button_report/event"),
            "Button",
            CapabilityKind::ButtonEvent,
        ),
        Some("relative_rotary") => text_observation(
            resource.pointer("/relative_rotary/relative_rotary_report/action"),
            "Dial",
            CapabilityKind::DimmerEvent,
        ),
        Some("zigbee_connectivity") => text_observation(
            resource.pointer("/status"),
            "Connectivity",
            CapabilityKind::Connectivity,
        ),
        _ => Vec::new(),
    }
}

fn light_observations(resource: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    if let Some(value) = resource.pointer("/on/on").and_then(Value::as_bool) {
        values.push(observation(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(value),
            None,
            true,
        ));
    }
    add_number(
        resource.pointer("/dimming/brightness"),
        "Brightness",
        CapabilityKind::Brightness,
        "%",
        true,
        &mut values,
    );
    add_number(
        resource.pointer("/color/xy/x"),
        "Colour X",
        CapabilityKind::ColorX,
        "",
        true,
        &mut values,
    );
    add_number(
        resource.pointer("/color/xy/y"),
        "Colour Y",
        CapabilityKind::ColorY,
        "",
        true,
        &mut values,
    );
    add_number(
        resource.pointer("/color_temperature/mirek"),
        "Colour temperature",
        CapabilityKind::ColorTemperature,
        "mired",
        true,
        &mut values,
    );
    values
}

fn contact_observation(resource: &Value) -> Vec<ObservedCapability> {
    resource
        .pointer("/contact_report/state")
        .or_else(|| resource.pointer("/contact/contact_report/state"))
        .and_then(Value::as_str)
        .map(|state| {
            vec![observation(
                "Contact",
                CapabilityKind::Contact,
                CapabilityValue::Boolean(state == "no_contact"),
                None,
                false,
            )]
        })
        .unwrap_or_default()
}

fn room_names(snapshot: &HueSnapshot) -> HashMap<String, String> {
    snapshot
        .resources
        .iter()
        .filter(|resource| matches!(resource_type(resource), Some("room" | "zone")))
        .filter_map(|resource| {
            Some((
                resource_id(resource)?.into(),
                resource.pointer("/metadata/name")?.as_str()?.into(),
            ))
        })
        .collect()
}

pub(super) fn resource_type(resource: &Value) -> Option<&str> {
    resource.get("type")?.as_str()
}
pub(super) fn resource_id(resource: &Value) -> Option<&str> {
    resource.get("id")?.as_str()
}
pub(super) fn owner_id(resource: &Value) -> Option<&str> {
    resource.pointer("/owner/rid")?.as_str()
}

fn boolean_observation(
    value: Option<&Value>,
    name: &str,
    kind: CapabilityKind,
) -> Vec<ObservedCapability> {
    value
        .and_then(Value::as_bool)
        .map(|value| {
            vec![observation(
                name,
                kind,
                CapabilityValue::Boolean(value),
                None,
                false,
            )]
        })
        .unwrap_or_default()
}
fn number_observation(
    value: Option<&Value>,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Vec<ObservedCapability> {
    value
        .and_then(Value::as_f64)
        .map(|value| {
            vec![observation(
                name,
                kind,
                CapabilityValue::Number(value),
                Some(unit),
                false,
            )]
        })
        .unwrap_or_default()
}
fn text_observation(
    value: Option<&Value>,
    name: &str,
    kind: CapabilityKind,
) -> Vec<ObservedCapability> {
    value
        .and_then(Value::as_str)
        .map(|value| {
            vec![observation(
                name,
                kind,
                CapabilityValue::Text(value.into()),
                None,
                false,
            )]
        })
        .unwrap_or_default()
}

fn add_number(
    value: Option<&Value>,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
    writable: bool,
    values: &mut Vec<ObservedCapability>,
) {
    if let Some(value) = value.and_then(Value::as_f64) {
        values.push(observation(
            name,
            kind,
            CapabilityValue::Number(value),
            (!unit.is_empty()).then_some(unit),
            writable,
        ));
    }
}
fn observation(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_owned_resources_into_physical_devices() {
        let snapshot = HueSnapshot {
            resources: vec![
                serde_json::json!({"id":"device-1","type":"device","metadata":{"name":"Hue motion"},"product_data":{"manufacturer_name":"Signify","model_id":"SML001"}}),
                serde_json::json!({"id":"motion-1","type":"motion","owner":{"rid":"device-1"},"motion":{"motion":true}}),
                serde_json::json!({"id":"temp-1","type":"temperature","owner":{"rid":"device-1"},"temperature":{"temperature":22.4}}),
            ],
        };
        let batches = map("home", "Home bridge", &snapshot);
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].name, "Hue motion");
        assert!(
            batches[0]
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::Temperature)
        );
    }
}
