use super::LightState;
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};

pub(super) enum Command {
    Power(Vec<u8>),
    Color(Vec<u8>),
    Infrared(Vec<u8>),
}

pub(super) fn encode(
    state: &LightState,
    kind: &CapabilityKind,
    value: &CapabilityValue,
    transition_ms: u32,
) -> Result<Command> {
    if *kind == CapabilityKind::Switch {
        let mut payload = Vec::with_capacity(6);
        payload.extend_from_slice(
            &(if value.boolean().context("power must be boolean")? {
                u16::MAX
            } else {
                0_u16
            })
            .to_le_bytes(),
        );
        payload.extend_from_slice(&transition_ms.to_le_bytes());
        return Ok(Command::Power(payload));
    }
    if *kind == CapabilityKind::InfraredBrightness {
        let level = scaled(number(value, 0.0, 100.0, "infrared brightness")?, 100.0);
        return Ok(Command::Infrared(level.to_le_bytes().to_vec()));
    }
    let mut hue = state.hue;
    let mut saturation = state.saturation;
    let mut brightness = state.brightness;
    let mut kelvin = state.kelvin;
    match kind {
        CapabilityKind::ColorHue => hue = number(value, 0.0, 360.0, "hue")?,
        CapabilityKind::ColorSaturation => saturation = number(value, 0.0, 100.0, "saturation")?,
        CapabilityKind::Brightness => brightness = number(value, 0.0, 100.0, "brightness")?,
        CapabilityKind::ColorTemperature => {
            kelvin =
                (1_000_000.0 / number(value, 153.0, 500.0, "colour temperature")?).round() as u16
        }
        _ => anyhow::bail!("unsupported LIFX command"),
    }
    let mut payload = vec![0_u8];
    payload.extend_from_slice(&scaled(hue, 360.0).to_le_bytes());
    payload.extend_from_slice(&scaled(saturation, 100.0).to_le_bytes());
    payload.extend_from_slice(&scaled(brightness, 100.0).to_le_bytes());
    payload.extend_from_slice(&kelvin.to_le_bytes());
    payload.extend_from_slice(&transition_ms.to_le_bytes());
    Ok(Command::Color(payload))
}

fn number(value: &CapabilityValue, min: f64, max: f64, name: &str) -> Result<f64> {
    Ok(value
        .number()
        .with_context(|| format!("{name} must be numeric"))?
        .clamp(min, max))
}
fn scaled(value: f64, maximum: f64) -> u16 {
    (value / maximum * f64::from(u16::MAX))
        .round()
        .clamp(0.0, f64::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brightness_commands_preserve_other_hsbk_channels() {
        let state = LightState {
            hue: 120.0,
            saturation: 50.0,
            brightness: 20.0,
            kelvin: 4000,
            power: true,
            label: String::new(),
        };
        let Command::Color(payload) = encode(
            &state,
            &CapabilityKind::Brightness,
            &CapabilityValue::Number(80.0),
            300,
        )
        .expect("command") else {
            panic!("color")
        };
        assert_eq!(u16::from_le_bytes([payload[7], payload[8]]), 4000);
        assert!(u16::from_le_bytes([payload[5], payload[6]]) > 52_000);
    }

    #[test]
    fn infrared_brightness_uses_the_full_protocol_range() {
        let state = LightState {
            hue: 0.0,
            saturation: 0.0,
            brightness: 100.0,
            kelvin: 4_000,
            power: true,
            label: String::new(),
        };
        let Command::Infrared(payload) = encode(
            &state,
            &CapabilityKind::InfraredBrightness,
            &CapabilityValue::Number(50.0),
            300,
        )
        .expect("infrared") else {
            panic!("infrared command")
        };
        assert_eq!(payload, 32_768_u16.to_le_bytes());
    }
}
