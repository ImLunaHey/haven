use chrono::DateTime;

use super::ObservedCapability;
use crate::domain::{CapabilityKind, CapabilityValue};

mod encryption;
pub use encryption::decode as decode_bthome_v2_encrypted;

pub fn bthome_object_capability(object_id: u8) -> Option<CapabilityKind> {
    match object_id {
        0x01 => Some(CapabilityKind::Battery),
        0x02 | 0x45 => Some(CapabilityKind::Temperature),
        0x03 | 0x2E => Some(CapabilityKind::Humidity),
        0x04 => Some(CapabilityKind::Pressure),
        0x05 => Some(CapabilityKind::Illuminance),
        0x06 | 0x07 => Some(CapabilityKind::Weight),
        0x08 => Some(CapabilityKind::DewPoint),
        0x0A | 0x4D => Some(CapabilityKind::Energy),
        0x0B | 0x5C => Some(CapabilityKind::Power),
        0x0C => Some(CapabilityKind::Voltage),
        0x0D => Some(CapabilityKind::Pm25),
        0x0E => Some(CapabilityKind::Pm10),
        0x0F => Some(CapabilityKind::GenericBoolean),
        0x10 => Some(CapabilityKind::PowerDetected),
        0x11 => Some(CapabilityKind::Opening),
        0x12 => Some(CapabilityKind::CarbonDioxide),
        0x13 => Some(CapabilityKind::VolatileOrganicCompounds),
        0x14 => Some(CapabilityKind::Moisture),
        0x15 => Some(CapabilityKind::BatteryLow),
        0x16 => Some(CapabilityKind::BatteryCharging),
        0x17 => Some(CapabilityKind::CarbonMonoxide),
        0x18 => Some(CapabilityKind::Cold),
        0x19 => Some(CapabilityKind::Connectivity),
        0x1A => Some(CapabilityKind::Door),
        0x1B => Some(CapabilityKind::GarageDoor),
        0x1C => Some(CapabilityKind::GasDetected),
        0x1D => Some(CapabilityKind::Heat),
        0x1E => Some(CapabilityKind::LightDetected),
        0x1F => Some(CapabilityKind::Lock),
        0x20 => Some(CapabilityKind::MoistureDetected),
        0x21 => Some(CapabilityKind::Motion),
        0x22 => Some(CapabilityKind::Moving),
        0x23 => Some(CapabilityKind::Occupancy),
        0x24 => Some(CapabilityKind::Plug),
        0x25 => Some(CapabilityKind::Presence),
        0x26 => Some(CapabilityKind::Problem),
        0x27 => Some(CapabilityKind::Running),
        0x28 => Some(CapabilityKind::Safety),
        0x29 => Some(CapabilityKind::Smoke),
        0x2A => Some(CapabilityKind::Sound),
        0x2B => Some(CapabilityKind::Tamper),
        0x2C => Some(CapabilityKind::Vibration),
        0x2D => Some(CapabilityKind::Window),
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
    while let Some(id) = data.get(offset).copied() {
        offset += 1;
        if id == 0 {
            let _ = take_unsigned(data, &mut offset, 1);
            continue;
        }
        let Some(observation) = decode_object(id, data, &mut offset) else {
            break;
        };
        observations.push(observation);
    }
    observations
}

fn decode_object(id: u8, data: &[u8], offset: &mut usize) -> Option<ObservedCapability> {
    match id {
        0x0f..=0x2d if !matches!(id, 0x12..=0x14) => decode_boolean(id, data, offset),
        0x3a => take_unsigned(data, offset, 1)
            .map(|value| text_observation(CapabilityKind::ButtonEvent, button_event(value as u8))),
        0x50 => take_unsigned(data, offset, 4)
            .and_then(|value| DateTime::from_timestamp(value.into(), 0))
            .map(|value| text_observation(CapabilityKind::Timestamp, value.to_rfc3339())),
        0x53 => take_text(data, offset).map(|value| text_observation(CapabilityKind::Text, value)),
        0x54 => take_raw(data, offset).map(|value| text_observation(CapabilityKind::Raw, value)),
        0x64 => take_unsigned(data, offset, 1).map(|value| {
            text_observation(
                CapabilityKind::LightDetected,
                match value {
                    0 => "dark",
                    1 => "twilight",
                    _ => "bright",
                },
            )
        }),
        _ => decode_numeric(id, data, offset),
    }
}

fn decode_boolean(id: u8, data: &[u8], offset: &mut usize) -> Option<ObservedCapability> {
    let kind = bthome_object_capability(id)?;
    let value = take_unsigned(data, offset, 1)?;
    Some(boolean_observation(
        kind,
        if matches!(id, 0x1f | 0x28) {
            value == 0
        } else {
            value != 0
        },
    ))
}

fn decode_numeric(id: u8, data: &[u8], offset: &mut usize) -> Option<ObservedCapability> {
    let spec = numeric_spec(id)?;
    let raw = if spec.signed {
        take_signed(data, offset, spec.bytes)? as f64
    } else {
        take_unsigned(data, offset, spec.bytes)? as f64
    };
    Some(number_observation(spec.kind, raw * spec.scale, spec.unit))
}

struct NumericSpec {
    kind: CapabilityKind,
    bytes: usize,
    signed: bool,
    scale: f64,
    unit: &'static str,
}

fn numeric_spec(id: u8) -> Option<NumericSpec> {
    low_numeric_spec(id).or_else(|| high_numeric_spec(id))
}

fn low_numeric_spec(id: u8) -> Option<NumericSpec> {
    let (kind, bytes, signed, scale, unit) = match id {
        0x01 => (CapabilityKind::Battery, 1, false, 1.0, "%"),
        0x02 => (CapabilityKind::Temperature, 2, true, 0.01, "°C"),
        0x03 => (CapabilityKind::Humidity, 2, false, 0.01, "%"),
        0x04 => (CapabilityKind::Pressure, 3, false, 0.01, "hPa"),
        0x05 => (CapabilityKind::Illuminance, 3, false, 0.01, "lx"),
        0x06 => (CapabilityKind::Weight, 2, false, 0.01, "kg"),
        0x07 => (CapabilityKind::Weight, 2, false, 0.01, "lb"),
        0x08 => (CapabilityKind::DewPoint, 2, true, 0.01, "°C"),
        0x09 => (CapabilityKind::Count, 1, false, 1.0, ""),
        0x0a => (CapabilityKind::Energy, 3, false, 0.001, "kWh"),
        0x0b => (CapabilityKind::Power, 3, false, 0.01, "W"),
        0x0c => (CapabilityKind::Voltage, 2, false, 0.001, "V"),
        0x0d => (CapabilityKind::Pm25, 2, false, 1.0, "µg/m³"),
        0x0e => (CapabilityKind::Pm10, 2, false, 1.0, "µg/m³"),
        0x12 => (CapabilityKind::CarbonDioxide, 2, false, 1.0, "ppm"),
        0x13 => (
            CapabilityKind::VolatileOrganicCompounds,
            2,
            false,
            1.0,
            "µg/m³",
        ),
        0x14 => (CapabilityKind::Moisture, 2, false, 0.01, "%"),
        0x2e => (CapabilityKind::Humidity, 1, false, 1.0, "%"),
        0x2f => (CapabilityKind::Moisture, 1, false, 1.0, "%"),
        _ => return None,
    };
    Some(NumericSpec {
        kind,
        bytes,
        signed,
        scale,
        unit,
    })
}

fn high_numeric_spec(id: u8) -> Option<NumericSpec> {
    let (kind, bytes, signed, scale, unit) = match id {
        0x3d => (CapabilityKind::Count, 2, false, 1.0, ""),
        0x3e => (CapabilityKind::Count, 4, false, 1.0, ""),
        0x3f => (CapabilityKind::Rotation, 2, true, 0.1, "°"),
        0x40 => (CapabilityKind::Distance, 2, false, 1.0, "mm"),
        0x41 => (CapabilityKind::Distance, 2, false, 0.1, "m"),
        0x42 => (CapabilityKind::Duration, 3, false, 0.001, "s"),
        0x43 => (CapabilityKind::Current, 2, false, 0.001, "A"),
        0x44 => (CapabilityKind::Speed, 2, false, 0.01, "m/s"),
        0x45 => (CapabilityKind::Temperature, 2, true, 0.1, "°C"),
        0x46 => (CapabilityKind::UvIndex, 1, false, 0.1, ""),
        0x47 => (CapabilityKind::Volume, 2, false, 0.1, "L"),
        0x48 => (CapabilityKind::Volume, 2, false, 1.0, "mL"),
        0x49 => (CapabilityKind::VolumeFlowRate, 2, false, 0.001, "m³/h"),
        0x4a => (CapabilityKind::Voltage, 2, false, 0.1, "V"),
        0x4b => (CapabilityKind::Gas, 3, false, 0.001, "m³"),
        0x4c => (CapabilityKind::Gas, 4, false, 0.001, "m³"),
        0x4d => (CapabilityKind::Energy, 4, false, 0.001, "kWh"),
        0x4e => (CapabilityKind::Volume, 4, false, 0.001, "L"),
        0x4f => (CapabilityKind::Water, 4, false, 0.001, "L"),
        0x51 => (CapabilityKind::Acceleration, 2, false, 0.001, "m/s²"),
        0x52 => (CapabilityKind::Gyroscope, 2, false, 0.001, "°/s"),
        0x55 => (CapabilityKind::VolumeStorage, 4, false, 0.001, "L"),
        0x56 => (CapabilityKind::Conductivity, 2, false, 1.0, "µS/cm"),
        0x57 => (CapabilityKind::Temperature, 1, true, 1.0, "°C"),
        0x58 => (CapabilityKind::Temperature, 1, true, 0.35, "°C"),
        0x59 => (CapabilityKind::Count, 1, true, 1.0, ""),
        0x5a => (CapabilityKind::Count, 2, true, 1.0, ""),
        0x5b => (CapabilityKind::Count, 4, true, 1.0, ""),
        0x5c => (CapabilityKind::Power, 4, true, 0.01, "W"),
        0x5d => (CapabilityKind::Current, 2, true, 0.001, "A"),
        0x5e => (CapabilityKind::WindDirection, 2, false, 0.01, "°"),
        0x5f => (CapabilityKind::Precipitation, 2, false, 0.1, "mm"),
        0x60 => (CapabilityKind::Channel, 1, false, 1.0, ""),
        0x61 => (CapabilityKind::RotationalSpeed, 2, false, 1.0, "rpm"),
        0x62 => (CapabilityKind::Speed, 4, true, 0.000001, "m/s"),
        0x63 => (CapabilityKind::Acceleration, 4, true, 0.000001, "m/s²"),
        0x65 => (CapabilityKind::SettingsRevision, 1, false, 1.0, ""),
        _ => return None,
    };
    Some(NumericSpec {
        kind,
        bytes,
        signed,
        scale,
        unit,
    })
}

fn boolean_observation(kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

fn text_observation(kind: CapabilityKind, value: impl Into<String>) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable: false,
        options: vec![],
    }
}

fn number_observation(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
    }
}

fn take_text(data: &[u8], offset: &mut usize) -> Option<String> {
    let length = take_unsigned(data, offset, 1)? as usize;
    let bytes = data.get(*offset..*offset + length)?;
    *offset += length;
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}

fn take_raw(data: &[u8], offset: &mut usize) -> Option<String> {
    let length = take_unsigned(data, offset, 1)? as usize;
    let bytes = data.get(*offset..*offset + length)?;
    *offset += length;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn button_event(value: u8) -> &'static str {
    match value {
        1 => "press",
        2 => "double_press",
        3 => "triple_press",
        4 => "long_press",
        5 => "long_double_press",
        6 => "long_triple_press",
        0x80 => "hold_press",
        _ => "none",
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
    fn maps_objects_to_core_capabilities() {
        assert_eq!(
            bthome_object_capability(0x12),
            Some(CapabilityKind::CarbonDioxide)
        );
    }

    #[test]
    fn decodes_temperature_humidity_and_motion() {
        let decoded = decode_bthome_v2(&[0x40, 0x02, 0xa1, 0x08, 0x03, 0x7c, 0x11, 0x21, 0x01]);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].value, CapabilityValue::Number(22.09));
        assert_eq!(decoded[1].value, CapabilityValue::Number(44.76));
        assert_eq!(decoded[2].value, CapabilityValue::Boolean(true));
    }

    #[test]
    fn rejects_encrypted_or_truncated_data() {
        assert!(decode_bthome_v2(&[0x41, 0x02, 0]).is_empty());
        assert!(decode_bthome_v2(&[0x40, 0x02, 0]).is_empty());
    }

    #[test]
    fn decodes_current_numeric_and_binary_table() {
        let decoded = decode_bthome_v2(&[
            0x40, 0x04, 0x13, 0x8a, 0x01, 0x0b, 0x02, 0x1b, 0x00, 0x13, 0x33, 0x01, 0x1a, 0x01,
            0x28, 0x00, 0x2d, 0x01,
        ]);
        assert_eq!(decoded.len(), 6);
        assert!(matches!(decoded[0].kind, CapabilityKind::Pressure));
        assert_eq!(decoded[1].value, CapabilityValue::Number(69.14));
        assert!(matches!(
            decoded[2].kind,
            CapabilityKind::VolatileOrganicCompounds
        ));
        assert!(matches!(decoded[3].kind, CapabilityKind::Door));
        assert_eq!(decoded[4].value, CapabilityValue::Boolean(true));
        assert!(matches!(decoded[5].kind, CapabilityKind::Window));
    }

    #[test]
    fn decodes_text_timestamp_and_button_event() {
        let decoded = decode_bthome_v2(&[
            0x40, 0x3a, 0x02, 0x50, 0x5d, 0x39, 0x61, 0x64, 0x53, 0x05, b'H', b'e', b'l', b'l',
            b'o',
        ]);
        assert_eq!(decoded.len(), 3);
        assert_eq!(
            decoded[0].value,
            CapabilityValue::Text("double_press".into())
        );
        assert!(matches!(decoded[1].kind, CapabilityKind::Timestamp));
        assert_eq!(decoded[2].value, CapabilityValue::Text("Hello".into()));
    }

    #[test]
    fn normalises_lock_to_true_when_locked() {
        let decoded = decode_bthome_v2(&[0x40, 0x1f, 0x00, 0x1f, 0x01]);
        assert_eq!(decoded[0].value, CapabilityValue::Boolean(true));
        assert_eq!(decoded[1].value, CapabilityValue::Boolean(false));
    }
}
