use serde_json::Value;

use crate::domain::{CapabilityKind, CapabilityValue};

use super::ObservedCapability;

pub fn observations(payload: &Value) -> Vec<ObservedCapability> {
    payload
        .as_object()
        .into_iter()
        .flat_map(|object| object.iter())
        .filter_map(|(key, value)| parse_field(key, value))
        .collect()
}

fn parse_field(key: &str, value: &Value) -> Option<ObservedCapability> {
    numeric_sensor(key, value)
        .or_else(|| binary_field(key, value))
        .or_else(|| numeric_control(key, value))
        .or_else(|| text_field(key, value))
}

fn numeric_sensor(key: &str, value: &Value) -> Option<ObservedCapability> {
    let (kind, unit) = match key {
        "temperature" | "local_temperature" => (CapabilityKind::Temperature, "°C"),
        "humidity" => (CapabilityKind::Humidity, "%"),
        "pressure" => (CapabilityKind::Pressure, "hPa"),
        "illuminance" | "illuminance_lux" => (CapabilityKind::Illuminance, "lx"),
        "battery" => (CapabilityKind::Battery, "%"),
        "voltage" => (CapabilityKind::Voltage, "V"),
        "current" => (CapabilityKind::Current, "A"),
        "power" => (CapabilityKind::Power, "W"),
        "energy" => (CapabilityKind::Energy, "kWh"),
        "linkquality" => (CapabilityKind::SignalStrength, "lqi"),
        "co2" => (CapabilityKind::CarbonDioxide, "ppm"),
        "voc" | "voc_index" => (CapabilityKind::VolatileOrganicCompoundsParts, "ppb"),
        "pm25" => (CapabilityKind::Pm25, "µg/m³"),
        "pm10" => (CapabilityKind::Pm10, "µg/m³"),
        _ => return None,
    };
    Some(observation(
        kind,
        CapabilityValue::Number(value.as_f64()?),
        Some(unit),
        false,
    ))
}

fn binary_field(key: &str, value: &Value) -> Option<ObservedCapability> {
    let (kind, writable) = match key {
        "occupancy" => (CapabilityKind::Occupancy, false),
        "presence" => (CapabilityKind::Presence, false),
        "contact" => (CapabilityKind::Contact, false),
        "water_leak" => (CapabilityKind::MoistureDetected, false),
        "smoke" => (CapabilityKind::Smoke, false),
        "gas" => (CapabilityKind::GasDetected, false),
        "carbon_monoxide" => (CapabilityKind::CarbonMonoxide, false),
        "tamper" => (CapabilityKind::Tamper, false),
        "state" => (CapabilityKind::Switch, true),
        "oscillation" => (CapabilityKind::FanOscillating, true),
        _ => return None,
    };
    Some(observation(kind, mqtt_boolean(value)?, None, writable))
}

fn numeric_control(key: &str, value: &Value) -> Option<ObservedCapability> {
    let number = value.as_f64()?;
    let (kind, unit, number, writable) = match key {
        "brightness" => (CapabilityKind::Brightness, "%", number / 2.54, true),
        "position" => (CapabilityKind::CoverPosition, "%", number, true),
        "tilt" => (CapabilityKind::CoverTilt, "%", number, true),
        "color_temp" => (CapabilityKind::ColorTemperature, "mired", number, true),
        "color_hue" => (CapabilityKind::ColorHue, "°", number, true),
        "color_saturation" => (CapabilityKind::ColorSaturation, "%", number, true),
        "occupied_heating_setpoint" => (CapabilityKind::TargetTemperature, "°C", number, true),
        "pi_heating_demand" => (CapabilityKind::ValvePosition, "%", number, false),
        "percentage" => (
            CapabilityKind::FanPercentage,
            "%",
            number.clamp(0.0, 100.0),
            true,
        ),
        "target_humidity" | "humidity_setpoint" => (
            CapabilityKind::TargetHumidity,
            "%",
            number.clamp(0.0, 100.0),
            true,
        ),
        "valve_position" => (
            CapabilityKind::ValvePosition,
            "%",
            number.clamp(0.0, 100.0),
            true,
        ),
        _ => return None,
    };
    Some(observation(
        kind,
        CapabilityValue::Number(number),
        Some(unit),
        writable,
    ))
}

fn text_field(key: &str, value: &Value) -> Option<ObservedCapability> {
    let text = value.as_str()?;
    let (kind, writable) = match key {
        "system_mode" => (CapabilityKind::HvacMode, true),
        "running_state" => (CapabilityKind::HvacAction, false),
        "fan_mode" => (CapabilityKind::FanPresetMode, true),
        "direction" => (CapabilityKind::FanDirection, true),
        "effect" => (CapabilityKind::Effect, true),
        "action" => (CapabilityKind::ButtonEvent, false),
        "lock" => {
            return Some(observation(
                CapabilityKind::Lock,
                CapabilityValue::Boolean(matches!(
                    text.to_ascii_lowercase().as_str(),
                    "lock" | "locked"
                )),
                None,
                true,
            ));
        }
        _ => return None,
    };
    Some(observation(
        kind,
        CapabilityValue::Text(text.into()),
        None,
        writable,
    ))
}

fn observation(
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    }
}

fn mqtt_boolean(value: &Value) -> Option<CapabilityValue> {
    Some(CapabilityValue::Boolean(match value {
        Value::Bool(value) => *value,
        Value::String(value) => matches!(
            value.to_ascii_lowercase().as_str(),
            "on" | "true" | "open" | "occupied" | "detected"
        ),
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_sensor_and_binary_state() {
        let values = observations(&serde_json::json!({
            "temperature": 21.7,
            "humidity": 48.0,
            "occupancy": true,
            "state": "ON",
            "unknown_vendor_value": 42
        }));

        assert_eq!(values.len(), 4);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Temperature)
        );
        assert!(
            values
                .iter()
                .any(|value| value.value == CapabilityValue::Boolean(true))
        );
    }

    #[test]
    fn normalises_cover_climate_lock_and_events() {
        let values = observations(&serde_json::json!({
            "position": 72,
            "occupied_heating_setpoint": 20.5,
            "system_mode": "heat",
            "lock": "LOCK",
            "action": "double"
        }));

        assert_eq!(values.len(), 5);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::CoverPosition && value.writable)
        );
        assert!(values.iter().any(|value| value.kind == CapabilityKind::Lock
            && value.value == CapabilityValue::Boolean(true)));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::ButtonEvent && !value.writable)
        );
    }

    #[test]
    fn normalises_fan_humidity_and_valve_controls() {
        let values = observations(&serde_json::json!({
            "percentage": 65,
            "oscillation": "ON",
            "direction": "reverse",
            "target_humidity": 55,
            "valve_position": 42
        }));

        assert_eq!(values.len(), 5);
        assert!(values.iter().all(|value| value.writable));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::FanPercentage)
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::TargetHumidity)
        );
    }
}
