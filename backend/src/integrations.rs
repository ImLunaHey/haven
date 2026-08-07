//! Native protocol boundary. Adapters own protocol details and emit only core capabilities.
use crate::domain::{CapabilityKind, CapabilityValue};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq)]
pub enum NativeProtocol {
    Zigbee,
    Matter,
    Bluetooth,
    Mqtt,
}

#[derive(Debug, Clone)]
pub struct CapabilityObservation {
    pub protocol: NativeProtocol,
    pub address: String,
    pub endpoint: String,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub numeric_value: Option<f64>,
    pub boolean_value: Option<bool>,
    pub text_value: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredDevice {
    pub address: String,
    pub name: String,
    pub protocol: String,
    pub last_seen: DateTime<Utc>,
    pub rssi: Option<i16>,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ObservedCapability {
    pub kind: CapabilityKind,
    pub value: CapabilityValue,
    pub unit: Option<String>,
}

pub trait IntegrationAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn protocol(&self) -> NativeProtocol;
}

/// Maps standard Zigbee Cluster Library attributes without an MQTT bridge.
pub fn zigbee_cluster_capability(cluster: u16, attribute: u16) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0001, 0x0021) => Some(CapabilityKind::Battery),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x0500, 0x0002) => Some(CapabilityKind::Contact),
        (0x0702, 0x0000) => Some(CapabilityKind::Energy),
        (0x0B04, 0x0505) => Some(CapabilityKind::Voltage),
        (0x0B04, 0x0508) => Some(CapabilityKind::Current),
        (0x0B04, 0x050B) => Some(CapabilityKind::Power),
        _ => None,
    }
}

/// Maps Matter clusters to the same protocol-independent capability model.
pub fn matter_cluster_capability(cluster: u32, attribute: u32) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x002F, 0x0000) => Some(CapabilityKind::Power),
        (0x0091, 0x0000) => Some(CapabilityKind::Energy),
        _ => None,
    }
}

/// Maps BTHome v2 object identifiers received directly from BLE advertisements.
pub fn bthome_object_capability(object_id: u8) -> Option<CapabilityKind> {
    match object_id {
        0x01 => Some(CapabilityKind::Battery),
        0x02 | 0x45 => Some(CapabilityKind::Temperature),
        0x03 | 0x2E => Some(CapabilityKind::Humidity),
        0x05 => Some(CapabilityKind::Illuminance),
        0x0C => Some(CapabilityKind::Voltage),
        0x10 => Some(CapabilityKind::Power),
        0x12 => Some(CapabilityKind::CarbonDioxide),
        0x13 => Some(CapabilityKind::VolatileOrganicCompoundsParts),
        0x14 => Some(CapabilityKind::Moisture),
        0x15 => Some(CapabilityKind::MoistureDetected),
        0x21 => Some(CapabilityKind::Motion),
        0x2D => Some(CapabilityKind::Contact),
        _ => None,
    }
}

/// Decodes unencrypted BTHome v2 service data (UUID FCD2).
pub fn decode_bthome_v2(data: &[u8]) -> Vec<ObservedCapability> {
    if data.is_empty() || data[0] & 0b1110_0000 != 0b0100_0000 || data[0] & 1 != 0 {
        return vec![];
    }
    let mut offset = 1;
    let mut observations = vec![];
    while offset < data.len() {
        let id = data[offset];
        offset += 1;
        let decoded = match id {
            0x01 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Battery, value as f64, "%")),
            0x02 => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Temperature, value as f64 * 0.01, "°C")),
            0x03 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Humidity, value as f64 * 0.01, "%")),
            0x05 => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Illuminance, value as f64 * 0.01, "lx")),
            0x0c => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Voltage, value as f64 * 0.001, "V")),
            0x10 => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Power, value as f64 * 0.01, "W")),
            0x12 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::CarbonDioxide, value as f64, "ppm")),
            0x13 => take_unsigned(data, &mut offset, 2).map(|value| {
                observation(
                    CapabilityKind::VolatileOrganicCompoundsParts,
                    value as f64,
                    "ppb",
                )
            }),
            0x14 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Moisture, value as f64 * 0.01, "%")),
            0x15 | 0x21 | 0x2d => take_unsigned(data, &mut offset, 1).map(|value| {
                let kind = match id {
                    0x15 => CapabilityKind::MoistureDetected,
                    0x21 => CapabilityKind::Motion,
                    _ => CapabilityKind::Contact,
                };
                ObservedCapability {
                    kind,
                    value: CapabilityValue::Boolean(value != 0),
                    unit: None,
                }
            }),
            _ => None,
        };
        let Some(value) = decoded else {
            break;
        };
        observations.push(value);
    }
    observations
}

fn observation(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
    }
}

fn take_unsigned(data: &[u8], offset: &mut usize, bytes: usize) -> Option<u32> {
    let slice = data.get(*offset..*offset + bytes)?;
    *offset += bytes;
    Some(slice.iter().enumerate().fold(0u32, |value, (index, byte)| {
        value | (u32::from(*byte) << (index * 8))
    }))
}

fn take_signed(data: &[u8], offset: &mut usize, bytes: usize) -> Option<i32> {
    let unsigned = take_unsigned(data, offset, bytes)?;
    let shift = 32 - bytes * 8;
    Some(((unsigned << shift) as i32) >> shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_protocols_normalise_to_core_capabilities() {
        assert!(matches!(
            zigbee_cluster_capability(0x0402, 0),
            Some(CapabilityKind::Temperature)
        ));
        assert!(matches!(
            matter_cluster_capability(0x0406, 0),
            Some(CapabilityKind::Occupancy)
        ));
        assert!(matches!(
            bthome_object_capability(0x12),
            Some(CapabilityKind::CarbonDioxide)
        ));
    }

    #[test]
    fn decodes_bthome_temperature_humidity_and_motion() {
        let decoded = decode_bthome_v2(&[0x40, 0x02, 0xa1, 0x08, 0x03, 0x7c, 0x11, 0x21, 0x01]);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].value, CapabilityValue::Number(22.09));
        assert_eq!(decoded[1].value, CapabilityValue::Number(44.76));
        assert_eq!(decoded[2].value, CapabilityValue::Boolean(true));
    }

    #[test]
    fn rejects_encrypted_or_truncated_bthome_data() {
        assert!(decode_bthome_v2(&[0x41, 0x02, 0]).is_empty());
        assert!(decode_bthome_v2(&[0x40, 0x02, 0]).is_empty());
    }
}
