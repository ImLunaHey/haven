use uuid::Uuid;

use crate::{
    config,
    domain::{CapabilityKind, CapabilityValue},
    integrations,
};

pub(super) fn codec(
    uuid: Uuid,
    device: &config::BluetoothGattDeviceConfig,
) -> Option<config::BluetoothGattCharacteristicConfig> {
    if let Some(codec) = device
        .characteristics
        .iter()
        .find(|codec| Uuid::parse_str(&codec.uuid).ok() == Some(uuid))
    {
        return Some(codec.clone());
    }
    let short =
        |value: u16| Uuid::from_u128((u128::from(value) << 96) | 0x0000_1000_8000_0080_5f9b_34fb);
    let (kind, format, scale, unit) = if uuid == short(0x2A6E) {
        (
            CapabilityKind::Temperature,
            config::BluetoothGattValueFormat::Int16Le,
            0.01,
            "°C",
        )
    } else if uuid == short(0x2A6F) {
        (
            CapabilityKind::Humidity,
            config::BluetoothGattValueFormat::Uint16Le,
            0.01,
            "%",
        )
    } else if uuid == short(0x2A6D) {
        (
            CapabilityKind::Pressure,
            config::BluetoothGattValueFormat::Uint32Le,
            0.001,
            "hPa",
        )
    } else if uuid == short(0x2A19) {
        (
            CapabilityKind::Battery,
            config::BluetoothGattValueFormat::Uint8,
            1.0,
            "%",
        )
    } else {
        return None;
    };
    Some(config::BluetoothGattCharacteristicConfig {
        uuid: uuid.to_string(),
        kind,
        format,
        scale,
        offset: 0.0,
        unit: unit.into(),
        writable: false,
    })
}

pub(super) fn decode(
    bytes: &[u8],
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<integrations::ObservedCapability> {
    use config::BluetoothGattValueFormat as Format;
    let value = match codec.format {
        Format::Boolean => CapabilityValue::Boolean(*bytes.first()? != 0),
        Format::Utf8 => CapabilityValue::Text(String::from_utf8(bytes.to_vec()).ok()?),
        Format::Uint8 => {
            CapabilityValue::Number(f64::from(*bytes.first()?) * codec.scale + codec.offset)
        }
        Format::Uint16Le => CapabilityValue::Number(
            f64::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Int16Le => CapabilityValue::Number(
            f64::from(i16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Uint32Le => CapabilityValue::Number(
            u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Int32Le => CapabilityValue::Number(
            i32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Float32Le => CapabilityValue::Number(
            f64::from(f32::from_le_bytes(bytes.get(..4)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
    };
    Some(integrations::ObservedCapability {
        name: None,
        kind: codec.kind.clone(),
        value,
        unit: (!codec.unit.is_empty()).then(|| codec.unit.clone()),
        writable: codec.writable,
        options: Vec::new(),
    })
}

pub(crate) fn encode(
    value: &CapabilityValue,
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<Vec<u8>> {
    use config::BluetoothGattValueFormat as Format;
    match (&codec.format, value) {
        (Format::Boolean, CapabilityValue::Boolean(value)) => Some(vec![u8::from(*value)]),
        (Format::Utf8, CapabilityValue::Text(value)) => Some(value.as_bytes().to_vec()),
        (format, CapabilityValue::Number(value)) => {
            if codec.scale == 0.0 {
                return None;
            }
            let raw = (value - codec.offset) / codec.scale;
            match format {
                Format::Uint8 => Some(vec![raw.round() as u8]),
                Format::Uint16Le => Some((raw.round() as u16).to_le_bytes().to_vec()),
                Format::Int16Le => Some((raw.round() as i16).to_le_bytes().to_vec()),
                Format::Uint32Le => Some((raw.round() as u32).to_le_bytes().to_vec()),
                Format::Int32Le => Some((raw.round() as i32).to_le_bytes().to_vec()),
                Format::Float32Le => Some((raw as f32).to_le_bytes().to_vec()),
                Format::Boolean | Format::Utf8 => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn command_key(address: &str, kind: &CapabilityKind) -> String {
    let kind = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".into());
    format!("{address}:{kind}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_environmental_values_decode_to_core_capabilities() {
        let device = config::BluetoothGattDeviceConfig::default();
        let uuid = Uuid::parse_str("00002a6e-0000-1000-8000-00805f9b34fb")
            .expect("standard temperature UUID");
        let codec = codec(uuid, &device).expect("standard codec");
        let observation = decode(&2_215_i16.to_le_bytes(), &codec).expect("temperature value");
        assert_eq!(observation.kind, CapabilityKind::Temperature);
        assert!(
            observation
                .value
                .number()
                .is_some_and(|value| (value - 22.15).abs() < 1e-9)
        );
        assert_eq!(observation.unit.as_deref(), Some("°C"));
    }

    #[test]
    fn custom_codec_round_trips_writable_numbers() {
        let codec = config::BluetoothGattCharacteristicConfig {
            uuid: "00000000-0000-0000-0000-000000000001".into(),
            kind: CapabilityKind::Brightness,
            format: config::BluetoothGattValueFormat::Uint16Le,
            scale: 0.1,
            offset: -10.0,
            unit: "%".into(),
            writable: true,
        };
        let bytes = encode(&CapabilityValue::Number(42.0), &codec).expect("encoded GATT value");
        let decoded = decode(&bytes, &codec).expect("decoded GATT value");
        assert_eq!(decoded.value, CapabilityValue::Number(42.0));
        assert!(decoded.writable);
    }
}
