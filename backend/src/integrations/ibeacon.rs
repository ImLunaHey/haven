use uuid::Uuid;

use super::ObservedCapability;
use crate::domain::{CapabilityKind, CapabilityValue};

const IBEACON_TYPE: u8 = 0x02;
const IBEACON_LENGTH: u8 = 0x15;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IBeaconFrame {
    pub uuid: Uuid,
    pub major: u16,
    pub minor: u16,
    pub measured_power: i8,
}

pub fn decode(data: &[u8]) -> Option<IBeaconFrame> {
    if data.len() < 23 || data[0] != IBEACON_TYPE || data[1] != IBEACON_LENGTH {
        return None;
    }
    Some(IBeaconFrame {
        uuid: Uuid::from_slice(&data[2..18]).ok()?,
        major: u16::from_be_bytes(data[18..20].try_into().ok()?),
        minor: u16::from_be_bytes(data[20..22].try_into().ok()?),
        measured_power: data[22] as i8,
    })
}

pub fn stable_address(frame: &IBeaconFrame) -> String {
    format!("ibeacon:{}:{}:{}", frame.uuid, frame.major, frame.minor)
}

pub fn display_name(frame: &IBeaconFrame, advertised_name: Option<&str>) -> String {
    advertised_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            let suffix = frame.uuid.as_simple().to_string();
            format!(
                "iBeacon {} · {}:{}",
                &suffix[suffix.len().saturating_sub(6)..],
                frame.major,
                frame.minor
            )
        })
}

pub fn observations(frame: &IBeaconFrame, rssi: Option<i16>) -> Vec<ObservedCapability> {
    let mut observations = vec![boolean_observation(CapabilityKind::Presence, true)];
    if let Some(rssi) = rssi {
        observations.push(number_observation(
            CapabilityKind::SignalStrength,
            f64::from(rssi),
            "dBm",
        ));
        if let Some(distance) = estimate_distance_metres(rssi, frame.measured_power) {
            observations.push(number_observation(CapabilityKind::Distance, distance, "m"));
        }
    }
    observations
}

fn estimate_distance_metres(rssi: i16, measured_power: i8) -> Option<f64> {
    if rssi >= 0 || measured_power >= 0 {
        return None;
    }
    let ratio = f64::from(rssi) / f64::from(measured_power);
    let distance = if ratio < 1.0 {
        ratio.powi(10)
    } else {
        0.899_76 * ratio.powf(7.709_5) + 0.111
    };
    distance.is_finite().then(|| distance.clamp(0.01, 100.0))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_bytes() -> Vec<u8> {
        vec![
            0x02, 0x15, 0xf7, 0x82, 0x6d, 0xa6, 0x4f, 0xa2, 0x4e, 0x98, 0x80, 0x24, 0xbc, 0x5b,
            0x71, 0xe0, 0x89, 0x3e, 0x00, 0x01, 0x00, 0x2a, 0xc5,
        ]
    }

    #[test]
    fn decodes_apple_ibeacon_payloads_and_stable_identity() {
        let frame = decode(&frame_bytes()).expect("valid iBeacon frame");
        assert_eq!(
            frame.uuid,
            Uuid::parse_str("f7826da6-4fa2-4e98-8024-bc5b71e0893e").expect("uuid")
        );
        assert_eq!(frame.major, 1);
        assert_eq!(frame.minor, 42);
        assert_eq!(frame.measured_power, -59);
        assert_eq!(
            stable_address(&frame),
            "ibeacon:f7826da6-4fa2-4e98-8024-bc5b71e0893e:1:42"
        );
    }

    #[test]
    fn rejects_truncated_or_non_ibeacon_manufacturer_data() {
        assert!(decode(&frame_bytes()[..22]).is_none());
        let mut wrong_type = frame_bytes();
        wrong_type[0] = 0x01;
        assert!(decode(&wrong_type).is_none());
    }

    #[test]
    fn exposes_presence_signal_and_estimated_distance() {
        let frame = decode(&frame_bytes()).expect("valid frame");
        let observations = observations(&frame, Some(-65));
        assert_eq!(observations.len(), 3);
        assert_eq!(observations[0].kind, CapabilityKind::Presence);
        assert_eq!(observations[0].value, CapabilityValue::Boolean(true));
        assert_eq!(observations[1].kind, CapabilityKind::SignalStrength);
        assert!(
            observations[2]
                .value
                .number()
                .is_some_and(|value| value > 1.0)
        );
    }

    #[test]
    fn uses_advertised_names_and_safe_generated_fallbacks() {
        let frame = decode(&frame_bytes()).expect("valid frame");
        assert_eq!(display_name(&frame, Some("  Keys  ")), "Keys");
        assert_eq!(display_name(&frame, None), "iBeacon e0893e · 1:42");
    }
}
