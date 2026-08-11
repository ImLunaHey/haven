use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result};

pub(super) fn number_value(value: &CapabilityValue) -> Result<f64> {
    value.number().context("command requires a number")
}

pub(super) fn boolean(value: &CapabilityValue) -> Result<bool> {
    value.boolean().context("command requires a boolean")
}

pub(super) fn text(value: &CapabilityValue) -> Result<&str> {
    if let CapabilityValue::Text(value) = value {
        Ok(value)
    } else {
        anyhow::bail!("command requires text")
    }
}

pub(super) fn percent(value: &CapabilityValue) -> Result<f32> {
    Ok((number_value(value)? / 100.0).clamp(0.0, 1.0) as f32)
}

pub(super) fn context_number(context: &[ObservedCapability], kind: CapabilityKind) -> Option<f64> {
    context
        .iter()
        .find(|item| item.kind == kind)
        .and_then(|item| item.value.number())
}

pub(super) fn hsv_to_rgb(hue: f64, saturation: f64, value: f64) -> (f32, f32, f32) {
    let chroma = value * saturation;
    let sector = hue.rem_euclid(360.0) / 60.0;
    let secondary = chroma * (1.0 - (sector.rem_euclid(2.0) - 1.0).abs());
    let (red, green, blue) = match sector as u8 {
        0 => (chroma, secondary, 0.0),
        1 => (secondary, chroma, 0.0),
        2 => (0.0, chroma, secondary),
        3 => (0.0, secondary, chroma),
        4 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    let offset = value - chroma;
    (
        (red + offset) as f32,
        (green + offset) as f32,
        (blue + offset) as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_percent_commands_to_native_range() {
        assert_eq!(
            percent(&CapabilityValue::Number(35.0)).expect("percent"),
            0.35
        );
    }
}
