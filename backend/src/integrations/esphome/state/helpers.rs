use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) fn sensor_kind(device_class: &str, unit: Option<&str>) -> CapabilityKind {
    match device_class {
        "apparent_power" => CapabilityKind::ApparentPower,
        "aqi" => CapabilityKind::Aqi,
        "atmospheric_pressure" | "pressure" => CapabilityKind::AtmosphericPressure,
        "battery" => CapabilityKind::Battery,
        "carbon_dioxide" => CapabilityKind::CarbonDioxide,
        "carbon_monoxide" => CapabilityKind::CarbonMonoxide,
        "current" => CapabilityKind::Current,
        "data_rate" => CapabilityKind::DataRate,
        "data_size" => CapabilityKind::DataSize,
        "distance" => CapabilityKind::Distance,
        "duration" => CapabilityKind::Duration,
        "energy" => CapabilityKind::Energy,
        "frequency" => CapabilityKind::Frequency,
        "gas" => CapabilityKind::Gas,
        "humidity" => CapabilityKind::Humidity,
        "illuminance" => CapabilityKind::Illuminance,
        "moisture" => CapabilityKind::Moisture,
        "monetary" => CapabilityKind::Monetary,
        "nitrogen_dioxide" => CapabilityKind::NitrogenDioxide,
        "nitrogen_monoxide" => CapabilityKind::NitrogenMonoxide,
        "nitrous_oxide" => CapabilityKind::NitrousOxide,
        "ozone" => CapabilityKind::Ozone,
        "ph" => CapabilityKind::Ph,
        "pm1" => CapabilityKind::Pm1,
        "pm25" => CapabilityKind::Pm25,
        "pm10" => CapabilityKind::Pm10,
        "power" => CapabilityKind::Power,
        "power_factor" => CapabilityKind::PowerFactor,
        "precipitation" => CapabilityKind::Precipitation,
        "reactive_power" => CapabilityKind::ReactivePower,
        "signal_strength" => CapabilityKind::SignalStrength,
        "sound_pressure" => CapabilityKind::SoundPressure,
        "speed" => CapabilityKind::Speed,
        "sulphur_dioxide" => CapabilityKind::SulphurDioxide,
        "temperature" => CapabilityKind::Temperature,
        "timestamp" => CapabilityKind::Timestamp,
        "volatile_organic_compounds" => CapabilityKind::VolatileOrganicCompounds,
        "voltage" => CapabilityKind::Voltage,
        "volume" => CapabilityKind::Volume,
        "volume_flow_rate" => CapabilityKind::VolumeFlowRate,
        "water" => CapabilityKind::Water,
        "weight" => CapabilityKind::Weight,
        "wind_speed" => CapabilityKind::WindSpeed,
        _ => unit_kind(unit),
    }
}

fn unit_kind(unit: Option<&str>) -> CapabilityKind {
    match unit {
        Some("°C" | "°F") => CapabilityKind::Temperature,
        Some("%") => CapabilityKind::LoadPercentage,
        Some("W") => CapabilityKind::Power,
        Some("kWh" | "Wh") => CapabilityKind::Energy,
        Some("V") => CapabilityKind::Voltage,
        Some("A") => CapabilityKind::Current,
        _ => CapabilityKind::Raw,
    }
}

pub(super) fn binary_kind(device_class: &str) -> CapabilityKind {
    match device_class {
        "battery" => CapabilityKind::BatteryLow,
        "battery_charging" => CapabilityKind::BatteryCharging,
        "cold" => CapabilityKind::Cold,
        "connectivity" => CapabilityKind::Connectivity,
        "door" => CapabilityKind::Door,
        "garage_door" => CapabilityKind::GarageDoor,
        "gas" => CapabilityKind::GasDetected,
        "heat" => CapabilityKind::Heat,
        "light" => CapabilityKind::LightDetected,
        "lock" => CapabilityKind::Lock,
        "moisture" => CapabilityKind::MoistureDetected,
        "motion" => CapabilityKind::Motion,
        "moving" => CapabilityKind::Moving,
        "occupancy" => CapabilityKind::Occupancy,
        "opening" => CapabilityKind::Opening,
        "plug" => CapabilityKind::Plug,
        "power" => CapabilityKind::PowerDetected,
        "presence" => CapabilityKind::Presence,
        "problem" => CapabilityKind::Problem,
        "running" => CapabilityKind::Running,
        "safety" => CapabilityKind::Safety,
        "smoke" => CapabilityKind::Smoke,
        "sound" => CapabilityKind::Sound,
        "tamper" => CapabilityKind::Tamper,
        "update" => CapabilityKind::UpdateAvailable,
        "vibration" => CapabilityKind::Vibration,
        "window" => CapabilityKind::Window,
        _ => CapabilityKind::GenericBoolean,
    }
}

pub(super) fn boolean(kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    observation(
        kind,
        CapabilityValue::Boolean(value),
        None,
        writable,
        Vec::new(),
    )
}

pub(super) fn number(
    kind: CapabilityKind,
    value: f64,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    observation(
        kind,
        CapabilityValue::Number(value),
        unit,
        writable,
        Vec::new(),
    )
}

pub(super) fn text(
    kind: CapabilityKind,
    value: String,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    observation(kind, CapabilityValue::Text(value), None, writable, options)
}

fn observation(
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options,
    }
}

pub(super) fn rgb_to_hsv(red: f32, green: f32, blue: f32) -> (f64, f64) {
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == red {
        60.0 * ((green - blue) / delta).rem_euclid(6.0)
    } else if max == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max * 100.0 };
    (f64::from(hue), f64::from(saturation))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_environmental_sensors() {
        assert_eq!(
            sensor_kind("temperature", Some("°C")),
            CapabilityKind::Temperature
        );
        assert_eq!(binary_kind("occupancy"), CapabilityKind::Occupancy);
    }

    #[test]
    fn converts_rgb_to_consumer_color_controls() {
        let (hue, saturation) = rgb_to_hsv(0.0, 1.0, 0.0);
        assert!((hue - 120.0).abs() < 0.01);
        assert!((saturation - 100.0).abs() < 0.01);
    }
}
