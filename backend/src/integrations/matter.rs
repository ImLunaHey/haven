use crate::domain::{CapabilityKind, CapabilityValue};

use super::ObservedCapability;

mod bilresa;
mod bilresa_dual;
mod energy;
mod profiles;
mod switch;

struct DecodedValue {
    value: CapabilityValue,
    unit: Option<&'static str>,
    options: Vec<String>,
}

pub fn cluster_capability(cluster: u32, attribute: u32) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0404, 0x0000) => Some(CapabilityKind::VolumeFlowRate),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x040D, 0x0000) => Some(CapabilityKind::CarbonDioxide),
        (0x042A, 0x0000) => Some(CapabilityKind::Pm25),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x0300, 0x0007) => Some(CapabilityKind::ColorTemperature),
        (0x0101, 0x0000) => Some(CapabilityKind::Lock),
        (0x0201, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0201, 0x0011 | 0x0012) => Some(CapabilityKind::TargetTemperature),
        (0x002F, 0x000C) => Some(CapabilityKind::Battery),
        (0x005B, 0x0000) => Some(CapabilityKind::AirQuality),
        (0x0045, 0x0000) => Some(CapabilityKind::GenericBoolean),
        (0x0090, 0x0004 | 0x000B) => Some(CapabilityKind::Voltage),
        (0x0090, 0x0005 | 0x000C) => Some(CapabilityKind::Current),
        (0x0090, 0x0008 | 0x000D) => Some(CapabilityKind::Power),
        (0x0090, 0x0009) => Some(CapabilityKind::ReactivePower),
        (0x0090, 0x000A) => Some(CapabilityKind::ApparentPower),
        (0x0090, 0x000E) => Some(CapabilityKind::Frequency),
        (0x0090, 0x0011) => Some(CapabilityKind::PowerFactor),
        _ => None,
    }
}

pub fn attribute_observation(
    endpoint: u16,
    cluster: u32,
    attribute: u32,
    value: &matter_codec::Value,
) -> Option<ObservedCapability> {
    if let Some(observation) = switch::attribute(endpoint, cluster, attribute, value) {
        return Some(observation);
    }
    if cluster == 0x0091 {
        return energy::observation(attribute, value);
    }
    let kind = cluster_capability(cluster, attribute)?;
    let decoded = decode_value(&kind, value)?;
    let writable = matches!(
        kind,
        CapabilityKind::Switch
            | CapabilityKind::Brightness
            | CapabilityKind::Lock
            | CapabilityKind::TargetTemperature
    );
    Some(ObservedCapability {
        name: None,
        kind,
        value: decoded.value,
        unit: decoded.unit.map(str::to_owned),
        writable,
        options: decoded.options,
    })
}

pub fn event_observation(
    endpoint: u16,
    cluster: u32,
    event: u32,
    value: &matter_codec::Value,
) -> Option<ObservedCapability> {
    switch::event(endpoint, cluster, event, value)
}

pub fn profile_observation(
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    endpoint: u16,
    observation: ObservedCapability,
) -> ObservedCapability {
    profiles::apply(vendor_id, product_id, endpoint, observation)
}

pub fn profile_seed(
    vendor_id: Option<u16>,
    product_id: Option<u16>,
) -> Option<(String, String, Vec<ObservedCapability>)> {
    let seed = profiles::seed(vendor_id, product_id)?;
    Some((
        seed.manufacturer.into(),
        seed.model.into(),
        seed.observations,
    ))
}

fn decode_value(kind: &CapabilityKind, value: &matter_codec::Value) -> Option<DecodedValue> {
    match kind {
        CapabilityKind::Switch | CapabilityKind::GenericBoolean => boolean(value),
        CapabilityKind::Occupancy => occupancy(value),
        CapabilityKind::Lock => lock(value),
        CapabilityKind::AirQuality => air_quality(value),
        _ => numeric(kind, value),
    }
}

fn boolean(value: &matter_codec::Value) -> Option<DecodedValue> {
    let value = match value {
        matter_codec::Value::Bool(value) => *value,
        matter_codec::Value::Uint(value) => *value != 0,
        _ => return None,
    };
    Some(decoded(CapabilityValue::Boolean(value), None))
}

fn occupancy(value: &matter_codec::Value) -> Option<DecodedValue> {
    let matter_codec::Value::Uint(value) = value else {
        return None;
    };
    Some(decoded(CapabilityValue::Boolean(value & 1 != 0), None))
}

fn lock(value: &matter_codec::Value) -> Option<DecodedValue> {
    Some(decoded(
        CapabilityValue::Boolean(matches!(value, matter_codec::Value::Uint(1))),
        None,
    ))
}

fn air_quality(value: &matter_codec::Value) -> Option<DecodedValue> {
    let rating = match value {
        matter_codec::Value::Uint(1) => "good",
        matter_codec::Value::Uint(2) => "fair",
        matter_codec::Value::Uint(3) => "moderate",
        matter_codec::Value::Uint(4) => "poor",
        matter_codec::Value::Uint(5) => "very_poor",
        matter_codec::Value::Uint(6) => "extremely_poor",
        matter_codec::Value::Uint(_) => "unknown",
        _ => return None,
    };
    Some(DecodedValue {
        value: CapabilityValue::Text(rating.into()),
        unit: None,
        options: [
            "good",
            "fair",
            "moderate",
            "poor",
            "very_poor",
            "extremely_poor",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    })
}

fn numeric(kind: &CapabilityKind, value: &matter_codec::Value) -> Option<DecodedValue> {
    let number = numeric_value(value)?;
    let (number, unit) = match kind {
        CapabilityKind::Temperature | CapabilityKind::TargetTemperature => {
            (number / 100.0, Some("°C"))
        }
        CapabilityKind::Humidity => (number / 100.0, Some("%")),
        CapabilityKind::CarbonDioxide => (number, Some("ppm")),
        CapabilityKind::Pm25 => (number, Some("µg/m³")),
        CapabilityKind::Battery => (number / 2.0, Some("%")),
        CapabilityKind::Brightness => ((number * 100.0 / 254.0).clamp(0.0, 100.0), Some("%")),
        CapabilityKind::Illuminance if number > 0.0 && number < 65_535.0 => {
            (10_f64.powf((number - 1.0) / 10_000.0), Some("lx"))
        }
        CapabilityKind::ColorTemperature => (number, Some("mired")),
        CapabilityKind::Pressure => (number, Some("kPa")),
        CapabilityKind::VolumeFlowRate => (number / 10.0, Some("m³/h")),
        CapabilityKind::Voltage => (number / 1_000.0, Some("V")),
        CapabilityKind::Current => (number / 1_000.0, Some("A")),
        CapabilityKind::Power | CapabilityKind::ReactivePower | CapabilityKind::ApparentPower => {
            (number / 1_000.0, Some("W"))
        }
        CapabilityKind::Frequency => (number, Some("Hz")),
        CapabilityKind::PowerFactor => (number / 100.0, None),
        _ => return None,
    };
    Some(decoded(CapabilityValue::Number(number), unit))
}

fn numeric_value(value: &matter_codec::Value) -> Option<f64> {
    match value {
        matter_codec::Value::Uint(value) => Some(*value as f64),
        matter_codec::Value::Int(value) => Some(*value as f64),
        matter_codec::Value::Float(value) => Some(f64::from(*value)),
        matter_codec::Value::Double(value) => Some(*value),
        _ => None,
    }
}

fn decoded(value: CapabilityValue, unit: Option<&'static str>) -> DecodedValue {
    DecodedValue {
        value,
        unit,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_clusters_and_human_units() {
        assert_eq!(
            cluster_capability(0x0406, 0),
            Some(CapabilityKind::Occupancy)
        );
        let temperature = attribute_observation(1, 0x0402, 0, &matter_codec::Value::Int(2_215))
            .expect("temperature observation");
        assert_eq!(temperature.value, CapabilityValue::Number(22.15));
        assert_eq!(temperature.unit.as_deref(), Some("°C"));
        assert!(!temperature.writable);
    }

    #[test]
    fn decodes_the_occupancy_bitmap_as_live_motion() {
        let clear = attribute_observation(1, 0x0406, 0, &matter_codec::Value::Uint(0))
            .expect("clear occupancy observation");
        let detected = attribute_observation(1, 0x0406, 0, &matter_codec::Value::Uint(1))
            .expect("detected occupancy observation");

        assert_eq!(clear.value, CapabilityValue::Boolean(false));
        assert_eq!(detected.value, CapabilityValue::Boolean(true));
    }

    #[test]
    fn marks_level_control_writable() {
        let level = attribute_observation(1, 0x0008, 0, &matter_codec::Value::Uint(127))
            .expect("level observation");
        assert_eq!(level.kind, CapabilityKind::Brightness);
        assert!(level.writable);
        assert!(
            level
                .value
                .number()
                .is_some_and(|value| (value - 50.0).abs() < 0.1)
        );
    }

    #[test]
    fn power_source_is_battery_not_instantaneous_power() {
        let battery = attribute_observation(0, 0x002F, 0x000C, &matter_codec::Value::Uint(150))
            .expect("battery observation");
        assert_eq!(battery.kind, CapabilityKind::Battery);
        assert_eq!(battery.value, CapabilityValue::Number(75.0));
    }

    #[test]
    fn maps_matter_air_quality_concentrations() {
        let carbon_dioxide =
            attribute_observation(1, 0x040D, 0, &matter_codec::Value::Float(742.5))
                .expect("carbon dioxide observation");
        assert_eq!(carbon_dioxide.kind, CapabilityKind::CarbonDioxide);
        assert_eq!(carbon_dioxide.value, CapabilityValue::Number(742.5));
        assert_eq!(carbon_dioxide.unit.as_deref(), Some("ppm"));

        let pm25 = attribute_observation(1, 0x042A, 0, &matter_codec::Value::Float(6.25))
            .expect("PM2.5 observation");
        assert_eq!(pm25.kind, CapabilityKind::Pm25);
        assert_eq!(pm25.value, CapabilityValue::Number(6.25));
        assert_eq!(pm25.unit.as_deref(), Some("µg/m³"));
    }

    #[test]
    fn electrical_frequency_is_reported_in_hertz() {
        let frequency = attribute_observation(1, 0x0090, 0x000E, &matter_codec::Value::Int(50))
            .expect("frequency observation");
        assert_eq!(frequency.value, CapabilityValue::Number(50.0));
        assert_eq!(frequency.unit.as_deref(), Some("Hz"));
    }
}
