use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};

pub(super) fn encode(
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<String> {
    let (component_type, index) = parse_component(component)?;
    let command = match (component_type, kind) {
        ("power", CapabilityKind::Switch) => format!(
            "Power{} {}",
            index + 1,
            if value.boolean().context("power value must be boolean")? {
                "ON"
            } else {
                "OFF"
            }
        ),
        ("power", CapabilityKind::Brightness) => format!("Dimmer {}", bounded(value, 0.0, 100.0)?),
        ("power", CapabilityKind::ColorTemperature) => {
            format!("CT {}", bounded(value, 153.0, 500.0)?)
        }
        ("power", CapabilityKind::ColorHue) => format!("HSBColor1 {}", bounded(value, 0.0, 360.0)?),
        ("power", CapabilityKind::ColorSaturation) => {
            format!("HSBColor2 {}", bounded(value, 0.0, 100.0)?)
        }
        ("shutter", CapabilityKind::CoverPosition) => format!(
            "ShutterPosition{} {}",
            index + 1,
            bounded(value, 0.0, 100.0)?
        ),
        ("fan", CapabilityKind::FanPercentage) => format!(
            "FanSpeed {}",
            (bounded(value, 0.0, 100.0)? / 100.0 * 3.0).round()
        ),
        _ => anyhow::bail!("unsupported Tasmota command"),
    };
    Ok(command)
}

fn bounded(value: &CapabilityValue, minimum: f64, maximum: f64) -> Result<f64> {
    Ok(value
        .number()
        .context("command value must be numeric")?
        .clamp(minimum, maximum)
        .round())
}

fn parse_component(component: &str) -> Result<(&str, usize)> {
    let (kind, index) = component
        .split_once(':')
        .context("Tasmota component has no index")?;
    Ok((
        kind,
        index.parse().context("invalid Tasmota component index")?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_relay_light_cover_and_fan_commands() {
        assert_eq!(
            encode(
                "power:1",
                &CapabilityKind::Switch,
                &CapabilityValue::Boolean(true)
            )
            .expect("power"),
            "Power2 ON"
        );
        assert_eq!(
            encode(
                "power:0",
                &CapabilityKind::Brightness,
                &CapabilityValue::Number(55.2)
            )
            .expect("dimmer"),
            "Dimmer 55"
        );
        assert_eq!(
            encode(
                "shutter:0",
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(70.0)
            )
            .expect("cover"),
            "ShutterPosition1 70"
        );
        assert_eq!(
            encode(
                "fan:0",
                &CapabilityKind::FanPercentage,
                &CapabilityValue::Number(100.0)
            )
            .expect("fan"),
            "FanSpeed 3"
        );
    }
}
