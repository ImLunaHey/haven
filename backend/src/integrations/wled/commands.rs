use super::{
    WledSnapshot,
    color::{hsv_to_rgb, rgb_to_hsv},
    state::first_color,
};
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};
use serde_json::{Value, json};

pub(super) fn encode(
    snapshot: &WledSnapshot,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Value> {
    if component == "controller" {
        return controller_command(snapshot, kind, value);
    }
    let segment_id = component
        .strip_prefix("segment:")
        .context("unsupported WLED component")?
        .parse::<u64>()
        .context("invalid WLED segment")?;
    let change = match kind {
        CapabilityKind::Switch => json!({"on": boolean(value)?}),
        CapabilityKind::Brightness => json!({"bri": byte_percent(value)?}),
        CapabilityKind::Effect => json!({"fx": catalogue_index(&snapshot.effects, value)?}),
        CapabilityKind::Enumeration => json!({"pal": catalogue_index(&snapshot.palettes, value)?}),
        CapabilityKind::ColorHue | CapabilityKind::ColorSaturation => {
            json!({"col":[updated_color(snapshot, segment_id, kind, value)?]})
        }
        _ => anyhow::bail!("unsupported WLED segment command"),
    };
    let mut change = change
        .as_object()
        .cloned()
        .context("invalid WLED segment command")?;
    change.insert("id".into(), json!(segment_id));
    Ok(json!({"seg":[Value::Object(change)], "v":true}))
}

fn controller_command(
    snapshot: &WledSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Value> {
    match kind {
        CapabilityKind::Switch => Ok(json!({"on":boolean(value)?, "v":true})),
        CapabilityKind::Brightness => Ok(json!({"bri":byte_percent(value)?, "v":true})),
        CapabilityKind::Enumeration => {
            let name = text(value)?;
            let preset = if name == "None" {
                -1
            } else {
                snapshot
                    .presets
                    .iter()
                    .find(|(_, candidate)| candidate == name)
                    .map(|(id, _)| *id)
                    .context("unknown WLED preset")?
            };
            Ok(json!({"ps":preset, "v":true}))
        }
        _ => anyhow::bail!("unsupported WLED controller command"),
    }
}

fn updated_color(
    snapshot: &WledSnapshot,
    segment_id: u64,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<[u8; 3]> {
    let segment = snapshot
        .state
        .get("seg")
        .and_then(Value::as_array)
        .and_then(|segments| {
            segments
                .iter()
                .find(|segment| segment.get("id").and_then(Value::as_u64) == Some(segment_id))
        })
        .context("WLED segment disappeared")?;
    let rgb = first_color(segment).unwrap_or([255, 255, 255]);
    let (mut hue, mut saturation) = rgb_to_hsv(rgb);
    match kind {
        CapabilityKind::ColorHue => {
            hue = value
                .number()
                .context("hue must be numeric")?
                .clamp(0.0, 360.0)
        }
        CapabilityKind::ColorSaturation => {
            saturation = value
                .number()
                .context("saturation must be numeric")?
                .clamp(0.0, 100.0)
        }
        _ => {}
    }
    let brightness = rgb
        .into_iter()
        .max()
        .map_or(1.0, |channel| f64::from(channel) / 255.0);
    Ok(hsv_to_rgb(hue, saturation / 100.0, brightness))
}

fn catalogue_index(options: &[String], value: &CapabilityValue) -> Result<usize> {
    let value = text(value)?;
    options
        .iter()
        .position(|candidate| candidate == value)
        .context("unknown WLED catalogue value")
}

fn byte_percent(value: &CapabilityValue) -> Result<u8> {
    Ok((value
        .number()
        .context("brightness must be numeric")?
        .clamp(0.0, 100.0)
        / 100.0
        * 255.0)
        .round() as u8)
}

fn boolean(value: &CapabilityValue) -> Result<bool> {
    value.boolean().context("power must be boolean")
}
fn text(value: &CapabilityValue) -> Result<&str> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => anyhow::bail!("selection must be text"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> WledSnapshot {
        WledSnapshot {
            state: json!({"seg":[{"id":2,"col":[[255,0,0]]}]}),
            info: json!({}),
            effects: vec!["Solid".into(), "Breathe".into()],
            palettes: vec!["Default".into(), "Party".into()],
            presets: vec![(4, "Movie".into())],
        }
    }

    #[test]
    fn encodes_segment_effect_and_controller_preset() {
        assert_eq!(
            encode(
                &snapshot(),
                "segment:2",
                &CapabilityKind::Effect,
                &CapabilityValue::Text("Breathe".into())
            )
            .expect("effect")["seg"][0]["fx"],
            1
        );
        assert_eq!(
            encode(
                &snapshot(),
                "controller",
                &CapabilityKind::Enumeration,
                &CapabilityValue::Text("Movie".into())
            )
            .expect("preset")["ps"],
            4
        );
    }

    #[test]
    fn colour_commands_preserve_the_other_hsv_channel() {
        let payload = encode(
            &snapshot(),
            "segment:2",
            &CapabilityKind::ColorSaturation,
            &CapabilityValue::Number(50.0),
        )
        .expect("color");
        assert_eq!(payload["seg"][0]["col"][0], json!([255, 128, 128]));
    }
}
