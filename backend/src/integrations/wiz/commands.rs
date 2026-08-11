use super::{
    color::{hsv_to_rgb, rgb_to_hsv},
    state::{rgb, scenes},
};
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};
use serde_json::{Value, json};

pub(super) fn encode(
    pilot: &Value,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Value> {
    match kind {
        CapabilityKind::Switch => {
            Ok(json!({"state":value.boolean().context("power must be boolean")?}))
        }
        CapabilityKind::Brightness => Ok(
            json!({"dimming":value.number().context("brightness must be numeric")?.clamp(10.0, 100.0).round()}),
        ),
        CapabilityKind::ColorTemperature => Ok(
            json!({"temp":(1_000_000.0 / value.number().context("colour temperature must be numeric")?.clamp(153.0, 500.0)).round()}),
        ),
        CapabilityKind::ColorHue | CapabilityKind::ColorSaturation => {
            color_command(pilot, kind, value)
        }
        CapabilityKind::Effect => {
            let name = match value {
                CapabilityValue::Text(value) => value,
                _ => anyhow::bail!("scene must be text"),
            };
            let id = scenes()
                .iter()
                .find(|(_, candidate)| *candidate == name)
                .map(|(id, _)| *id)
                .context("unknown WiZ scene")?;
            Ok(json!({"sceneId":id}))
        }
        _ => anyhow::bail!("unsupported WiZ command"),
    }
}

fn color_command(pilot: &Value, kind: &CapabilityKind, value: &CapabilityValue) -> Result<Value> {
    let current = rgb(pilot).unwrap_or([255, 255, 255]);
    let (mut hue, mut saturation) = rgb_to_hsv(current);
    if *kind == CapabilityKind::ColorHue {
        hue = value
            .number()
            .context("hue must be numeric")?
            .clamp(0.0, 360.0);
    } else {
        saturation = value
            .number()
            .context("saturation must be numeric")?
            .clamp(0.0, 100.0);
    }
    let brightness = pilot
        .get("dimming")
        .and_then(Value::as_f64)
        .unwrap_or(100.0)
        / 100.0;
    let [red, green, blue] = hsv_to_rgb(hue, saturation / 100.0, brightness);
    Ok(json!({"r":red,"g":green,"b":blue}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_scene_and_preserves_hue_during_saturation_changes() {
        assert_eq!(
            encode(
                &json!({}),
                &CapabilityKind::Effect,
                &CapabilityValue::Text("TV Time".into())
            )
            .expect("scene")["sceneId"],
            18
        );
        assert_eq!(
            encode(
                &json!({"r":255,"g":0,"b":0,"dimming":100}),
                &CapabilityKind::ColorSaturation,
                &CapabilityValue::Number(50.0)
            )
            .expect("color"),
            json!({"r":255,"g":128,"b":128})
        );
    }
}
