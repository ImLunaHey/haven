use super::{
    HueSnapshot,
    state::{owner_id, resource_id, resource_type},
};
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};
use serde_json::{Value, json};

pub(super) fn encode(
    snapshot: &HueSnapshot,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<(&'static str, String, Value)> {
    if let Some(id) = component.strip_prefix("scene:") {
        anyhow::ensure!(
            *kind == CapabilityKind::ButtonEvent,
            "unsupported Hue scene command"
        );
        return Ok(("scene", id.into(), json!({"recall":{"action":"active"}})));
    }
    let (resource_type, resource) = if let Some(owner) = component.strip_prefix("device:") {
        (
            "light",
            snapshot
                .resources
                .iter()
                .find(|resource| {
                    resource_type(resource) == Some("light") && owner_id(resource) == Some(owner)
                })
                .context("Hue device has no light service")?,
        )
    } else if let Some(id) = component.strip_prefix("group:") {
        (
            "grouped_light",
            snapshot
                .resources
                .iter()
                .find(|resource| {
                    resource_type(resource) == Some("grouped_light")
                        && resource_id(resource) == Some(id)
                })
                .context("Hue grouped light disappeared")?,
        )
    } else {
        anyhow::bail!("unsupported Hue component");
    };
    let id = resource_id(resource)
        .context("Hue light omitted its id")?
        .to_owned();
    Ok((resource_type, id, light_payload(resource, kind, value)?))
}

fn light_payload(
    resource: &Value,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Value> {
    match kind {
        CapabilityKind::Switch => {
            Ok(json!({"on":{"on":value.boolean().context("power must be boolean")?}}))
        }
        CapabilityKind::Brightness => Ok(
            json!({"dimming":{"brightness":value.number().context("brightness must be numeric")?.clamp(0.0, 100.0)}}),
        ),
        CapabilityKind::ColorTemperature => Ok(
            json!({"color_temperature":{"mirek":value.number().context("colour temperature must be numeric")?.clamp(153.0, 500.0).round()}}),
        ),
        CapabilityKind::ColorX | CapabilityKind::ColorY => {
            let mut x = resource
                .pointer("/color/xy/x")
                .and_then(Value::as_f64)
                .unwrap_or(0.3127);
            let mut y = resource
                .pointer("/color/xy/y")
                .and_then(Value::as_f64)
                .unwrap_or(0.3290);
            if *kind == CapabilityKind::ColorX {
                x = value
                    .number()
                    .context("colour X must be numeric")?
                    .clamp(0.0, 1.0);
            } else {
                y = value
                    .number()
                    .context("colour Y must be numeric")?
                    .clamp(0.0, 1.0);
            }
            Ok(json!({"color":{"xy":{"x":x,"y":y}}}))
        }
        _ => anyhow::bail!("unsupported Hue light command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_colour_commands_preserve_the_other_coordinate() {
        let snapshot = HueSnapshot {
            resources: vec![
                serde_json::json!({"id":"light-1","type":"light","owner":{"rid":"device-1"},"color":{"xy":{"x":0.2,"y":0.3}}}),
            ],
        };
        let (_, id, payload) = encode(
            &snapshot,
            "device:device-1",
            &CapabilityKind::ColorX,
            &CapabilityValue::Number(0.5),
        )
        .expect("command");
        assert_eq!(id, "light-1");
        assert_eq!(payload["color"]["xy"], json!({"x":0.5,"y":0.3}));
    }
}
