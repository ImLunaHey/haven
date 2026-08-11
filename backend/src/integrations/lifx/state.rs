use super::address;
use super::hev::{self, HevStatus};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Result, ensure};

#[derive(Debug, Clone, PartialEq)]
pub struct LightState {
    pub hue: f64,
    pub saturation: f64,
    pub brightness: f64,
    pub kelvin: u16,
    pub power: bool,
    pub label: String,
}

impl LightState {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(payload.len() >= 52, "LIFX light state was truncated");
        Ok(Self {
            hue: scale(read_u16(payload, 0), 360.0),
            saturation: scale(read_u16(payload, 2), 100.0),
            brightness: scale(read_u16(payload, 4), 100.0),
            kelvin: read_u16(payload, 6),
            power: read_u16(payload, 10) > 0,
            label: String::from_utf8_lossy(&payload[12..44])
                .trim_end_matches('\0')
                .trim()
                .into(),
        })
    }
}

pub struct ComponentBatch {
    pub address: String,
    pub name: String,
    pub observations: Vec<ObservedCapability>,
}

pub(super) fn map(
    id: &str,
    configured_name: &str,
    state: &LightState,
    infrared: Option<f64>,
    hev: Option<&HevStatus>,
) -> ComponentBatch {
    let name = if state.label.is_empty() {
        configured_name
    } else {
        &state.label
    };
    let mut observations = vec![
        observation(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(state.power),
            None,
            true,
        ),
        observation(
            "Brightness",
            CapabilityKind::Brightness,
            CapabilityValue::Number(state.brightness),
            Some("%"),
            true,
        ),
        observation(
            "Hue",
            CapabilityKind::ColorHue,
            CapabilityValue::Number(state.hue),
            Some("°"),
            true,
        ),
        observation(
            "Saturation",
            CapabilityKind::ColorSaturation,
            CapabilityValue::Number(state.saturation),
            Some("%"),
            true,
        ),
    ];
    if state.kelvin > 0 {
        observations.push(observation(
            "Colour temperature",
            CapabilityKind::ColorTemperature,
            CapabilityValue::Number((1_000_000.0 / f64::from(state.kelvin)).clamp(153.0, 500.0)),
            Some("mired"),
            true,
        ));
    }
    if let Some(infrared) = infrared {
        observations.push(observation(
            "Night vision",
            CapabilityKind::InfraredBrightness,
            CapabilityValue::Number(infrared),
            Some("%"),
            true,
        ));
    }
    if let Some(hev) = hev {
        observations.extend(hev::observations(hev));
    }
    ComponentBatch {
        address: address(id),
        name: name.into(),
        observations,
    }
}

fn read_u16(payload: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([payload[offset], payload[offset + 1]])
}
fn scale(value: u16, maximum: f64) -> f64 {
    f64::from(value) / f64::from(u16::MAX) * maximum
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
    fn decodes_state_hsbk_power_and_label() {
        let mut payload = vec![0_u8; 52];
        payload[0..2].copy_from_slice(&u16::MAX.to_le_bytes());
        payload[4..6].copy_from_slice(&32_768_u16.to_le_bytes());
        payload[6..8].copy_from_slice(&4_000_u16.to_le_bytes());
        payload[10..12].copy_from_slice(&u16::MAX.to_le_bytes());
        payload[12..22].copy_from_slice(b"Floor lamp");
        let state = LightState::decode(&payload).expect("state");
        assert_eq!(state.hue, 360.0);
        assert!(state.power);
        assert_eq!(state.label, "Floor lamp");
    }

    #[test]
    fn infrared_capability_exists_only_on_supported_products() {
        let state = LightState {
            hue: 0.0,
            saturation: 0.0,
            brightness: 100.0,
            kelvin: 4_000,
            power: true,
            label: "Camera light".into(),
        };
        assert!(
            map("camera", "Camera light", &state, Some(75.0), None)
                .observations
                .iter()
                .any(|capability| capability.kind == CapabilityKind::InfraredBrightness)
        );
        assert!(
            !map("plain", "Plain light", &state, None, None)
                .observations
                .iter()
                .any(|capability| capability.kind == CapabilityKind::InfraredBrightness)
        );
    }
}
