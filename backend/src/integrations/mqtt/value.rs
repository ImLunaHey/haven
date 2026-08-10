use crate::domain::CapabilityKind;

#[derive(Clone, Copy)]
pub(super) enum MqttValueType {
    Auto,
    Boolean,
    Number,
    Text,
}

pub(super) fn component_kind(
    component: &str,
    device_class: Option<&str>,
) -> Option<CapabilityKind> {
    if let Some(device_class) = device_class
        && let Ok(kind) = serde_json::from_value::<CapabilityKind>(serde_json::Value::String(
            device_class.to_string(),
        ))
    {
        return Some(kind);
    }
    Some(match component {
        "binary_sensor" | "input_boolean" => CapabilityKind::GenericBoolean,
        "switch" | "light" => CapabilityKind::Switch,
        "fan" => CapabilityKind::Fan,
        "lock" => CapabilityKind::Lock,
        "sensor" | "number" | "input_number" => CapabilityKind::Raw,
        "select" | "input_select" => CapabilityKind::Enumeration,
        "text" | "input_text" => CapabilityKind::Text,
        "button" | "device_trigger" | "event" => CapabilityKind::ButtonEvent,
        "cover" => CapabilityKind::CoverState,
        "valve" => CapabilityKind::ValvePosition,
        "climate" => CapabilityKind::HvacMode,
        "humidifier" => CapabilityKind::Switch,
        "water_heater" => CapabilityKind::WaterHeaterMode,
        "siren" => CapabilityKind::Siren,
        "alarm_control_panel" => CapabilityKind::AlarmState,
        "camera" => CapabilityKind::CameraStream,
        "image" => CapabilityKind::Snapshot,
        "device_tracker" => CapabilityKind::Location,
        "update" => CapabilityKind::UpdateVersion,
        "vacuum" => CapabilityKind::VacuumState,
        "lawn_mower" => CapabilityKind::LawnMowerState,
        "remote" => CapabilityKind::RemoteCommand,
        _ => return None,
    })
}

pub(super) fn kind_value_type(kind: &CapabilityKind) -> MqttValueType {
    if is_boolean(kind) {
        MqttValueType::Boolean
    } else if is_number(kind) {
        MqttValueType::Number
    } else if matches!(kind, CapabilityKind::Raw) {
        MqttValueType::Auto
    } else {
        MqttValueType::Text
    }
}

fn is_boolean(kind: &CapabilityKind) -> bool {
    matches!(
        kind,
        CapabilityKind::Switch
            | CapabilityKind::Fan
            | CapabilityKind::Lock
            | CapabilityKind::Siren
            | CapabilityKind::GenericBoolean
            | CapabilityKind::UpdateInstalling
            | CapabilityKind::FanOscillating
            | CapabilityKind::MediaMuted
            | CapabilityKind::BatteryLow
            | CapabilityKind::BatteryCharging
            | CapabilityKind::Cold
            | CapabilityKind::Door
            | CapabilityKind::GarageDoor
            | CapabilityKind::GasDetected
            | CapabilityKind::Heat
            | CapabilityKind::LightDetected
            | CapabilityKind::Moving
            | CapabilityKind::Opening
            | CapabilityKind::Plug
            | CapabilityKind::PowerDetected
            | CapabilityKind::Problem
            | CapabilityKind::Running
            | CapabilityKind::Safety
            | CapabilityKind::Sound
            | CapabilityKind::Vibration
            | CapabilityKind::Window
            | CapabilityKind::Occupancy
            | CapabilityKind::Motion
            | CapabilityKind::Contact
            | CapabilityKind::Presence
            | CapabilityKind::Smoke
            | CapabilityKind::Tamper
            | CapabilityKind::MoistureDetected
            | CapabilityKind::Connectivity
    )
}

fn is_number(kind: &CapabilityKind) -> bool {
    is_measurement(kind) || is_numeric_control(kind)
}

fn is_measurement(kind: &CapabilityKind) -> bool {
    matches!(
        kind,
        CapabilityKind::AbsoluteHumidity
            | CapabilityKind::ApparentPower
            | CapabilityKind::Area
            | CapabilityKind::AtmosphericPressure
            | CapabilityKind::Temperature
            | CapabilityKind::TemperatureDelta
            | CapabilityKind::Humidity
            | CapabilityKind::Pressure
            | CapabilityKind::Illuminance
            | CapabilityKind::Battery
            | CapabilityKind::AirQuality
            | CapabilityKind::Power
            | CapabilityKind::Energy
            | CapabilityKind::Current
            | CapabilityKind::Voltage
            | CapabilityKind::Frequency
            | CapabilityKind::Aqi
            | CapabilityKind::BloodGlucoseConcentration
            | CapabilityKind::CarbonDioxide
            | CapabilityKind::CarbonMonoxide
            | CapabilityKind::Conductivity
            | CapabilityKind::DataRate
            | CapabilityKind::DataSize
            | CapabilityKind::Distance
            | CapabilityKind::Duration
            | CapabilityKind::EnergyDistance
            | CapabilityKind::EnergyStorage
            | CapabilityKind::Pm1
            | CapabilityKind::Pm25
            | CapabilityKind::Pm4
            | CapabilityKind::Pm10
            | CapabilityKind::Gas
            | CapabilityKind::Irradiance
            | CapabilityKind::Moisture
            | CapabilityKind::Monetary
            | CapabilityKind::NitrogenDioxide
            | CapabilityKind::NitrogenMonoxide
            | CapabilityKind::NitrousOxide
            | CapabilityKind::Ozone
            | CapabilityKind::Ph
            | CapabilityKind::PowerFactor
            | CapabilityKind::Precipitation
            | CapabilityKind::PrecipitationIntensity
            | CapabilityKind::Radon
            | CapabilityKind::ReactiveEnergy
            | CapabilityKind::ReactivePower
            | CapabilityKind::SignalStrength
            | CapabilityKind::SoundPressure
            | CapabilityKind::Speed
            | CapabilityKind::SulphurDioxide
            | CapabilityKind::Uptime
            | CapabilityKind::VolatileOrganicCompounds
            | CapabilityKind::VolatileOrganicCompoundsParts
            | CapabilityKind::Volume
            | CapabilityKind::VolumeFlowRate
            | CapabilityKind::VolumeStorage
            | CapabilityKind::Water
            | CapabilityKind::Weight
            | CapabilityKind::WindDirection
            | CapabilityKind::WindSpeed
    )
}

fn is_numeric_control(kind: &CapabilityKind) -> bool {
    matches!(
        kind,
        CapabilityKind::Acceleration
            | CapabilityKind::Channel
            | CapabilityKind::Count
            | CapabilityKind::DewPoint
            | CapabilityKind::Gyroscope
            | CapabilityKind::Rotation
            | CapabilityKind::RotationalSpeed
            | CapabilityKind::UvIndex
            | CapabilityKind::Brightness
            | CapabilityKind::ColorTemperature
            | CapabilityKind::ColorHue
            | CapabilityKind::ColorSaturation
            | CapabilityKind::ColorX
            | CapabilityKind::ColorY
            | CapabilityKind::FanPercentage
            | CapabilityKind::CoverPosition
            | CapabilityKind::CoverTilt
            | CapabilityKind::TargetTemperature
            | CapabilityKind::TargetTemperatureHigh
            | CapabilityKind::TargetTemperatureLow
            | CapabilityKind::TargetHumidity
            | CapabilityKind::ValvePosition
            | CapabilityKind::MediaVolume
            | CapabilityKind::MediaPosition
            | CapabilityKind::SirenDuration
            | CapabilityKind::Latitude
            | CapabilityKind::Longitude
            | CapabilityKind::UpdateProgress
    )
}

pub(super) fn value_field(template: &str) -> Option<String> {
    let start = template.find("value_json.")? + "value_json.".len();
    let field = template[start..]
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>();
    (!field.is_empty()).then_some(field)
}

pub(super) fn state_value(payload: &[u8], field: Option<&str>) -> Option<serde_json::Value> {
    let text = std::str::from_utf8(payload).ok()?.trim();
    let parsed = serde_json::from_str::<serde_json::Value>(text)
        .unwrap_or_else(|_| serde_json::Value::String(text.to_string()));
    if let Some(field) = field {
        return parsed.get(field).cloned();
    }
    if let serde_json::Value::Object(object) = &parsed {
        object.get("state").or_else(|| object.get("value")).cloned()
    } else {
        Some(parsed)
    }
}

pub(super) fn state_boolean(
    value: &serde_json::Value,
    payload_on: &str,
    payload_off: &str,
    kind: &CapabilityKind,
) -> Option<bool> {
    if let Some(value) = value.as_bool() {
        return Some(value);
    }
    if let Some(value) = value.as_f64() {
        return match value {
            1.0 => Some(true),
            0.0 => Some(false),
            _ => None,
        };
    }
    let value = value.as_str()?.trim();
    if value.eq_ignore_ascii_case(payload_on) {
        return Some(true);
    }
    if value.eq_ignore_ascii_case(payload_off) {
        return Some(false);
    }
    let normalised = value.to_ascii_lowercase();
    if matches!(kind, CapabilityKind::Lock) {
        return match normalised.as_str() {
            "locked" => Some(true),
            "unlocked" => Some(false),
            _ => None,
        };
    }
    match normalised.as_str() {
        "true" | "on" | "open" | "home" | "detected" => Some(true),
        "false" | "off" | "closed" | "not_home" | "clear" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_template_fields() {
        assert_eq!(
            value_field("{{ value_json.temperature }}").as_deref(),
            Some("temperature")
        );
        assert_eq!(value_field("{{ value }}"), None);
    }

    #[test]
    fn decodes_common_boolean_payloads() {
        assert_eq!(
            state_boolean(&"ON".into(), "ON", "OFF", &CapabilityKind::Switch),
            Some(true)
        );
        assert_eq!(
            state_boolean(&"unlocked".into(), "LOCK", "UNLOCK", &CapabilityKind::Lock),
            Some(false)
        );
        assert_eq!(
            state_boolean(&2.into(), "ON", "OFF", &CapabilityKind::Switch),
            None
        );
    }
}
