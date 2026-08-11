use super::{LightState, hev::HevStatus, matrix, multizone};
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};

pub(super) enum Command {
    Power(Vec<u8>),
    Color(Vec<u8>),
    Infrared(Vec<u8>),
    HevCycle(Vec<u8>),
    HevConfiguration(Vec<u8>),
    Relay(Vec<u8>),
    Matrix(Vec<Vec<u8>>),
    MultiZone {
        extended: bool,
        payloads: Vec<Vec<u8>>,
    },
    FirmwareEffect {
        message_type: u16,
        payload: Vec<u8>,
    },
    ButtonConfiguration(Vec<u8>),
}

pub(super) fn encode(
    state: &LightState,
    hev: Option<&HevStatus>,
    extended_multizone: bool,
    kind: &CapabilityKind,
    value: &CapabilityValue,
    transition_ms: u32,
) -> Result<Command> {
    match kind {
        CapabilityKind::Switch => encode_power(value, transition_ms),
        CapabilityKind::InfraredBrightness => encode_infrared(value),
        CapabilityKind::SanitisingCycle
        | CapabilityKind::SanitisingDuration
        | CapabilityKind::SanitisingIndicator => encode_hev(hev, kind, value),
        CapabilityKind::LightZones => encode_zones(value, extended_multizone, transition_ms),
        CapabilityKind::LightMatrix => {
            let CapabilityValue::LightMatrix(matrix) = value else {
                anyhow::bail!("light matrix must be typed matrix data")
            };
            Ok(Command::Matrix(matrix::payloads(matrix, transition_ms)?))
        }
        CapabilityKind::ColorHue
        | CapabilityKind::ColorSaturation
        | CapabilityKind::Brightness
        | CapabilityKind::ColorTemperature => encode_color(state, kind, value, transition_ms),
        _ => anyhow::bail!("unsupported LIFX command"),
    }
}

fn encode_power(value: &CapabilityValue, transition_ms: u32) -> Result<Command> {
    let level = if value.boolean().context("power must be boolean")? {
        u16::MAX
    } else {
        0
    };
    let mut payload = level.to_le_bytes().to_vec();
    payload.extend_from_slice(&transition_ms.to_le_bytes());
    Ok(Command::Power(payload))
}

fn encode_infrared(value: &CapabilityValue) -> Result<Command> {
    let level = scaled(number(value, 0.0, 100.0, "infrared brightness")?, 100.0);
    Ok(Command::Infrared(level.to_le_bytes().to_vec()))
}

fn encode_hev(
    hev: Option<&HevStatus>,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Command> {
    if *kind == CapabilityKind::SanitisingCycle {
        let mut payload = vec![u8::from(
            value
                .boolean()
                .context("sanitising cycle must be boolean")?,
        )];
        payload.extend_from_slice(&0_u32.to_le_bytes());
        return Ok(Command::HevCycle(payload));
    }
    let configuration = hev
        .and_then(|status| status.configuration.as_ref())
        .context("LIFX device does not expose HEV cycle configuration")?;
    let indication = if *kind == CapabilityKind::SanitisingIndicator {
        value
            .boolean()
            .context("sanitising indication must be boolean")?
    } else {
        configuration.indication
    };
    let duration = if *kind == CapabilityKind::SanitisingDuration {
        number(value, 1.0, f64::from(u32::MAX), "sanitising duration")?.round() as u32
    } else {
        configuration.duration_seconds
    };
    let mut payload = vec![u8::from(indication)];
    payload.extend_from_slice(&duration.to_le_bytes());
    Ok(Command::HevConfiguration(payload))
}

fn encode_zones(value: &CapabilityValue, extended: bool, transition_ms: u32) -> Result<Command> {
    let CapabilityValue::LightColors(colors) = value else {
        anyhow::bail!("light zones must be a typed color list")
    };
    let payloads = if extended {
        multizone::extended_payloads(colors, transition_ms)?
    } else {
        multizone::legacy_payloads(colors, transition_ms)?
    };
    Ok(Command::MultiZone { extended, payloads })
}

fn encode_color(
    state: &LightState,
    kind: &CapabilityKind,
    value: &CapabilityValue,
    transition_ms: u32,
) -> Result<Command> {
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
        _ => anyhow::bail!("unsupported LIFX color command"),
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
            None,
            false,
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
            None,
            false,
            &CapabilityKind::InfraredBrightness,
            &CapabilityValue::Number(50.0),
            300,
        )
        .expect("infrared") else {
            panic!("infrared command")
        };
        assert_eq!(payload, 32_768_u16.to_le_bytes());
    }

    #[test]
    fn hev_commands_preserve_the_other_configuration_value() {
        let state = LightState {
            hue: 0.0,
            saturation: 0.0,
            brightness: 100.0,
            kelvin: 4_000,
            power: true,
            label: String::new(),
        };
        let hev = HevStatus {
            cycle: super::super::hev::HevCycle {
                duration_seconds: 3_600,
                remaining_seconds: 0,
                last_power: false,
            },
            configuration: Some(super::super::hev::HevConfiguration {
                indication: true,
                duration_seconds: 3_600,
            }),
            last_result: None,
        };
        let Command::HevConfiguration(payload) = encode(
            &state,
            Some(&hev),
            false,
            &CapabilityKind::SanitisingDuration,
            &CapabilityValue::Number(7_200.0),
            300,
        )
        .expect("duration") else {
            panic!("HEV configuration")
        };
        assert_eq!(payload[0], 1);
        assert_eq!(
            u32::from_le_bytes(payload[1..5].try_into().expect("duration")),
            7_200
        );

        let Command::HevCycle(payload) = encode(
            &state,
            Some(&hev),
            false,
            &CapabilityKind::SanitisingCycle,
            &CapabilityValue::Boolean(true),
            300,
        )
        .expect("cycle") else {
            panic!("HEV cycle")
        };
        assert_eq!(payload, vec![1, 0, 0, 0, 0]);
    }

    #[test]
    fn extended_zone_commands_are_chunked_without_untyped_json() {
        let state = LightState {
            hue: 0.0,
            saturation: 0.0,
            brightness: 100.0,
            kelvin: 4_000,
            power: true,
            label: String::new(),
        };
        let colors = (0..90)
            .map(|index| crate::domain::LightColor {
                hue: f64::from(index),
                saturation: 80.0,
                brightness: 50.0,
                kelvin: 3_500,
            })
            .collect();
        let Command::MultiZone { extended, payloads } = encode(
            &state,
            None,
            true,
            &CapabilityKind::LightZones,
            &CapabilityValue::LightColors(colors),
            300,
        )
        .expect("zones") else {
            panic!("multizone command")
        };
        assert!(extended);
        assert_eq!(payloads.len(), 2);
        assert_eq!(payloads[0][7], 82);
        assert_eq!(payloads[1][7], 8);
    }
}
