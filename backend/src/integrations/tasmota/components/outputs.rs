use super::{ComponentBatch, observation};
use crate::domain::{CapabilityKind, CapabilityValue};
use serde_json::Value;

pub(super) fn map(configured_id: &str, device_name: &str, state: &Value) -> Vec<ComponentBatch> {
    let mut batches = relay_batches(configured_id, device_name, state);
    batches.extend(shutter_batches(configured_id, device_name, state));
    if let Some(speed) = state.get("FanSpeed").and_then(Value::as_f64) {
        batches.push(ComponentBatch {
            address: super::super::address(configured_id, "fan:0"),
            name: format!("{device_name} · Fan"),
            observations: vec![observation(
                "Speed",
                CapabilityKind::FanPercentage,
                CapabilityValue::Number((speed / 3.0 * 100.0).clamp(0.0, 100.0)),
                Some("%"),
                true,
            )],
        });
    }
    batches
}

fn relay_batches(configured_id: &str, device_name: &str, state: &Value) -> Vec<ComponentBatch> {
    let Some(object) = state.as_object() else {
        return Vec::new();
    };
    let mut relays = object
        .iter()
        .filter_map(|(key, value)| power_index(key).map(|index| (index, value)))
        .collect::<Vec<_>>();
    relays.sort_by_key(|(index, _)| *index);
    relays.dedup_by_key(|(index, _)| *index);
    relays
        .into_iter()
        .filter_map(|(index, value)| {
            let enabled = parse_on(value)?;
            let mut observations = vec![observation(
                "Power",
                CapabilityKind::Switch,
                CapabilityValue::Boolean(enabled),
                None,
                true,
            )];
            if index == 0 {
                add_light_state(state, &mut observations);
            }
            Some(ComponentBatch {
                address: super::super::address(configured_id, &format!("power:{index}")),
                name: format!("{device_name} · Output {}", index + 1),
                observations,
            })
        })
        .collect()
}

fn add_light_state(state: &Value, values: &mut Vec<crate::integrations::ObservedCapability>) {
    if let Some(value) = state.get("Dimmer").and_then(Value::as_f64) {
        values.push(observation(
            "Brightness",
            CapabilityKind::Brightness,
            CapabilityValue::Number(value),
            Some("%"),
            true,
        ));
    }
    if let Some(value) = state.get("CT").and_then(Value::as_f64) {
        values.push(observation(
            "Colour temperature",
            CapabilityKind::ColorTemperature,
            CapabilityValue::Number(value),
            Some("mired"),
            true,
        ));
    }
    if let Some(parts) = state
        .get("HSBColor")
        .and_then(Value::as_str)
        .map(|value| value.split(',').collect::<Vec<_>>())
    {
        if let Some(value) = parts.first().and_then(|value| value.parse::<f64>().ok()) {
            values.push(observation(
                "Hue",
                CapabilityKind::ColorHue,
                CapabilityValue::Number(value),
                Some("°"),
                true,
            ));
        }
        if let Some(value) = parts.get(1).and_then(|value| value.parse::<f64>().ok()) {
            values.push(observation(
                "Saturation",
                CapabilityKind::ColorSaturation,
                CapabilityValue::Number(value),
                Some("%"),
                true,
            ));
        }
    }
}

fn shutter_batches(configured_id: &str, device_name: &str, state: &Value) -> Vec<ComponentBatch> {
    let Some(object) = state.as_object() else {
        return Vec::new();
    };
    object
        .iter()
        .filter_map(|(key, value)| {
            let index = key
                .strip_prefix("Shutter")?
                .parse::<usize>()
                .ok()?
                .checked_sub(1)?;
            let position = value
                .get("Position")
                .and_then(Value::as_f64)
                .or_else(|| value.as_f64())?;
            Some(ComponentBatch {
                address: super::super::address(configured_id, &format!("shutter:{index}")),
                name: format!("{device_name} · Shutter {}", index + 1),
                observations: vec![observation(
                    "Position",
                    CapabilityKind::CoverPosition,
                    CapabilityValue::Number(position),
                    Some("%"),
                    true,
                )],
            })
        })
        .collect()
}

fn power_index(key: &str) -> Option<usize> {
    let suffix = key.strip_prefix("POWER")?;
    if suffix.is_empty() {
        Some(0)
    } else {
        suffix.parse::<usize>().ok()?.checked_sub(1)
    }
}

fn parse_on(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| {
        value
            .as_str()
            .map(|value| matches!(value.to_ascii_uppercase().as_str(), "ON" | "1" | "TRUE"))
    })
}
