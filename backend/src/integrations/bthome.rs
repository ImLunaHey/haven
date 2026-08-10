use super::ObservedCapability;
use crate::domain::{CapabilityKind, CapabilityValue};
use aes::Aes128;
use ccm::{
    Ccm,
    aead::{AeadInPlace, KeyInit, Nonce, Tag},
    consts::{U4, U13},
};
use chrono::DateTime;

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
    while offset < data.len() {
        let id = data[offset];
        offset += 1;
        let decoded = match id {
            0x00 => {
                take_unsigned(data, &mut offset, 1);
                continue;
            }
            0x01 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Battery, value as f64, "%")),
            0x02 => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Temperature, value as f64 * 0.01, "°C")),
            0x03 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Humidity, value as f64 * 0.01, "%")),
            0x04 => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Pressure, value as f64 * 0.01, "hPa")),
            0x05 => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Illuminance, value as f64 * 0.01, "lx")),
            0x06 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Weight, value as f64 * 0.01, "kg")),
            0x07 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Weight, value as f64 * 0.01, "lb")),
            0x08 => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::DewPoint, value as f64 * 0.01, "°C")),
            0x09 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x0a => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Energy, value as f64 * 0.001, "kWh")),
            0x0b => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Power, value as f64 * 0.01, "W")),
            0x0c => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Voltage, value as f64 * 0.001, "V")),
            0x0d => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Pm25, value as f64, "µg/m³")),
            0x0e => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Pm10, value as f64, "µg/m³")),
            0x0f..=0x2d if id != 0x12 && id != 0x13 && id != 0x14 => bthome_object_capability(id)
                .and_then(|kind| {
                    take_unsigned(data, &mut offset, 1).map(|value| {
                        boolean_observation(
                            kind,
                            if matches!(id, 0x1f | 0x28) {
                                value == 0
                            } else {
                                value != 0
                            },
                        )
                    })
                }),
            0x12 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::CarbonDioxide, value as f64, "ppm")),
            0x13 => take_unsigned(data, &mut offset, 2).map(|value| {
                observation(
                    CapabilityKind::VolatileOrganicCompounds,
                    value as f64,
                    "µg/m³",
                )
            }),
            0x14 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Moisture, value as f64 * 0.01, "%")),
            0x2e => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Humidity, value as f64, "%")),
            0x2f => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Moisture, value as f64, "%")),
            0x3a => take_unsigned(data, &mut offset, 1).map(|value| {
                text_observation(CapabilityKind::ButtonEvent, button_event(value as u8))
            }),
            0x3d => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x3e => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x3f => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Rotation, value as f64 * 0.1, "°")),
            0x40 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Distance, value as f64, "mm")),
            0x41 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Distance, value as f64 * 0.1, "m")),
            0x42 => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Duration, value as f64 * 0.001, "s")),
            0x43 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Current, value as f64 * 0.001, "A")),
            0x44 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Speed, value as f64 * 0.01, "m/s")),
            0x45 => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Temperature, value as f64 * 0.1, "°C")),
            0x46 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::UvIndex, value as f64 * 0.1, "")),
            0x47 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Volume, value as f64 * 0.1, "L")),
            0x48 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Volume, value as f64, "mL")),
            0x49 => take_unsigned(data, &mut offset, 2).map(|value| {
                observation(CapabilityKind::VolumeFlowRate, value as f64 * 0.001, "m³/h")
            }),
            0x4a => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Voltage, value as f64 * 0.1, "V")),
            0x4b => take_unsigned(data, &mut offset, 3)
                .map(|value| observation(CapabilityKind::Gas, value as f64 * 0.001, "m³")),
            0x4c => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Gas, value as f64 * 0.001, "m³")),
            0x4d => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Energy, value as f64 * 0.001, "kWh")),
            0x4e => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Volume, value as f64 * 0.001, "L")),
            0x4f => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Water, value as f64 * 0.001, "L")),
            0x50 => take_unsigned(data, &mut offset, 4)
                .and_then(|value| DateTime::from_timestamp(value.into(), 0))
                .map(|value| text_observation(CapabilityKind::Timestamp, value.to_rfc3339())),
            0x51 => take_unsigned(data, &mut offset, 2).map(|value| {
                observation(CapabilityKind::Acceleration, value as f64 * 0.001, "m/s²")
            }),
            0x52 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Gyroscope, value as f64 * 0.001, "°/s")),
            0x53 => take_text(data, &mut offset)
                .map(|value| text_observation(CapabilityKind::Text, value)),
            0x54 => take_raw(data, &mut offset)
                .map(|value| text_observation(CapabilityKind::Raw, value)),
            0x55 => take_unsigned(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::VolumeStorage, value as f64 * 0.001, "L")),
            0x56 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Conductivity, value as f64, "µS/cm")),
            0x57 => take_signed(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Temperature, value as f64, "°C")),
            0x58 => take_signed(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Temperature, value as f64 * 0.35, "°C")),
            0x59 => take_signed(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x5a => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x5b => take_signed(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Count, value as f64, "")),
            0x5c => take_signed(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Power, value as f64 * 0.01, "W")),
            0x5d => take_signed(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Current, value as f64 * 0.001, "A")),
            0x5e => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::WindDirection, value as f64 * 0.01, "°")),
            0x5f => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::Precipitation, value as f64 * 0.1, "mm")),
            0x60 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::Channel, value as f64, "")),
            0x61 => take_unsigned(data, &mut offset, 2)
                .map(|value| observation(CapabilityKind::RotationalSpeed, value as f64, "rpm")),
            0x62 => take_signed(data, &mut offset, 4)
                .map(|value| observation(CapabilityKind::Speed, value as f64 * 0.000001, "m/s")),
            0x63 => take_signed(data, &mut offset, 4).map(|value| {
                observation(
                    CapabilityKind::Acceleration,
                    value as f64 * 0.000001,
                    "m/s²",
                )
            }),
            0x64 => take_unsigned(data, &mut offset, 1).map(|value| {
                text_observation(
                    CapabilityKind::LightDetected,
                    match value {
                        0 => "dark",
                        1 => "twilight",
                        _ => "bright",
                    },
                )
            }),
            0x65 => take_unsigned(data, &mut offset, 1)
                .map(|value| observation(CapabilityKind::SettingsRevision, value as f64, "")),
            _ => None,
        };
        let Some(value) = decoded else {
            break;
        };
        observations.push(value);
    }
    observations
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

/// Authenticates and decodes an encrypted BTHome v2 service-data value.
pub fn decode_bthome_v2_encrypted(
    data: &[u8],
    mac: &[u8; 6],
    key: &[u8; 16],
) -> Option<(u32, Vec<ObservedCapability>)> {
    type BthomeCipher = Ccm<Aes128, U4, U13>;
    if data.len() < 10 || data[0] & 0b1110_0001 != 0b0100_0001 {
        return None;
    }
    let counter_start = data.len() - 8;
    let mic_start = data.len() - 4;
    let counter_bytes: [u8; 4] = data[counter_start..mic_start].try_into().ok()?;
    let counter = u32::from_le_bytes(counter_bytes);
    let mut nonce_bytes = [0_u8; 13];
    nonce_bytes[..6].copy_from_slice(mac);
    nonce_bytes[6..8].copy_from_slice(&[0xd2, 0xfc]);
    nonce_bytes[8] = data[0];
    nonce_bytes[9..].copy_from_slice(&counter_bytes);
    let cipher = BthomeCipher::new_from_slice(key).ok()?;
    let mut plaintext = data[1..counter_start].to_vec();
    cipher
        .decrypt_in_place_detached(
            Nonce::<BthomeCipher>::from_slice(&nonce_bytes),
            b"",
            &mut plaintext,
            Tag::<BthomeCipher>::from_slice(&data[mic_start..]),
        )
        .ok()?;
    let mut unencrypted = Vec::with_capacity(plaintext.len() + 1);
    unencrypted.push(data[0] & !1);
    unencrypted.extend(plaintext);
    Some((counter, decode_bthome_v2(&unencrypted)))
}

fn observation(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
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
