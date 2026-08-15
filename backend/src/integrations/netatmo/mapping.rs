use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceFamily {
    Home,
    Room,
    Module,
    Weather,
    Aircare,
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub home_id: Option<String>,
    pub family: DeviceFamily,
    pub raw: Value,
}

pub fn address(id: &str) -> String {
    format!("netatmo:{id}")
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let raw = &device.raw;
    let data = raw.get("dashboard_data").unwrap_or(raw);
    let mut values = Vec::new();
    telemetry(raw, data, &mut values);
    signal_and_air_quality(raw, data, &mut values);
    safety(device, &mut values);
    climate(raw, &mut values);
    controls(raw, &mut values);
    schedule(raw, &mut values);
    values
}

fn telemetry(raw: &Value, data: &Value, values: &mut Vec<ObservedCapability>) {
    for (keys, kind, unit) in [
        (
            &["Temperature", "temperature", "therm_measured_temperature"][..],
            CapabilityKind::Temperature,
            "°C",
        ),
        (&["Humidity", "humidity"][..], CapabilityKind::Humidity, "%"),
        (&["CO2", "co2"][..], CapabilityKind::CarbonDioxide, "ppm"),
        (&["Noise", "noise"][..], CapabilityKind::SoundPressure, "dB"),
        (
            &["Pressure", "pressure", "AbsolutePressure"][..],
            CapabilityKind::AtmosphericPressure,
            "hPa",
        ),
        (
            &["Rain", "rain", "sum_rain_1"][..],
            CapabilityKind::Precipitation,
            "mm",
        ),
        (
            &["WindStrength", "wind_strength"][..],
            CapabilityKind::WindSpeed,
            "km/h",
        ),
        (
            &["WindAngle", "wind_angle"][..],
            CapabilityKind::WindDirection,
            "°",
        ),
        (
            &["GustStrength", "gust_strength"][..],
            CapabilityKind::Speed,
            "km/h",
        ),
        (
            &["battery_percent", "battery"][..],
            CapabilityKind::Battery,
            "%",
        ),
        (&["power", "Power"][..], CapabilityKind::Power, "W"),
        (&["energy", "Energy"][..], CapabilityKind::Energy, "kWh"),
    ] {
        if let Some(value) = number_any(data, keys).or_else(|| number_any(raw, keys)) {
            values.push(number(kind, value, unit));
        }
    }
    if let Some(reachable) = raw.get("reachable").and_then(Value::as_bool) {
        values.push(boolean(CapabilityKind::Connectivity, reachable, false));
    }
}

fn signal_and_air_quality(raw: &Value, data: &Value, values: &mut Vec<ObservedCapability>) {
    for (key, label) in [
        ("rf_status", "Radio signal"),
        ("wifi_status", "Wi-Fi signal"),
    ] {
        if let Some(value) = raw.get(key).and_then(Value::as_i64) {
            values.push(ObservedCapability {
                name: Some(label.into()),
                kind: CapabilityKind::Enumeration,
                value: CapabilityValue::Text(signal_quality(value).into()),
                unit: None,
                writable: false,
                options: vec![],
            });
        }
    }
    if let Some(value) = raw
        .get("health_idx")
        .or_else(|| data.get("health_idx"))
        .and_then(Value::as_i64)
    {
        values.push(ObservedCapability {
            name: Some("Air quality health".into()),
            kind: CapabilityKind::AirQuality,
            value: CapabilityValue::Text(
                match value {
                    0 => "healthy",
                    1 => "fine",
                    2 => "fair",
                    3 => "poor",
                    _ => "unhealthy",
                }
                .into(),
            ),
            unit: None,
            writable: false,
            options: vec![],
        });
    }
}

fn safety(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    let raw = &device.raw;
    if let Some(status) = raw.get("status").and_then(Value::as_str)
        && matches!(device.model.as_deref(), Some("NACamDoorTag"))
    {
        if matches!(status, "open" | "closed") {
            values.push(boolean(CapabilityKind::Contact, status == "open", false));
        }
        if matches!(status, "calibration_failed" | "maintenance" | "no_news") {
            values.push(boolean(CapabilityKind::Problem, true, false));
        }
    }
    if let Some(value) = bool_any(raw, &["smoke", "smoke_detected"]) {
        values.push(boolean(CapabilityKind::Smoke, value, false));
    }
    if let Some(value) = bool_any(raw, &["co", "carbon_monoxide_detected"]) {
        values.push(boolean(CapabilityKind::CarbonMonoxide, value, false));
    }
    if let Some(value) = bool_any(raw, &["presence", "person_detected"]) {
        values.push(boolean(CapabilityKind::Occupancy, value, false));
    }
}

fn climate(raw: &Value, values: &mut Vec<ObservedCapability>) {
    if let Some(target) = number_any(
        raw,
        &["therm_setpoint_temperature", "cooling_setpoint_temperature"],
    ) {
        values.push(number_writable(
            CapabilityKind::TargetTemperature,
            target,
            "°C",
        ));
    }
    if let Some(mode) = raw
        .get("therm_setpoint_mode")
        .or_else(|| raw.get("cooling_setpoint_mode"))
        .and_then(Value::as_str)
    {
        values.push(text(
            CapabilityKind::ClimatePreset,
            mode,
            true,
            vec!["schedule", "away", "hg", "manual", "home", "off", "max"],
        ));
    }
    if let Some(mode) = raw.get("therm_mode").and_then(Value::as_str) {
        values.push(text(
            CapabilityKind::ClimatePreset,
            mode,
            true,
            vec!["schedule", "away", "hg", "off"],
        ));
    }
    if let Some(request) = number_any(raw, &["heating_power_request", "cooling_power_request"]) {
        values.push(text(
            CapabilityKind::HvacAction,
            if request > 0.0 { "heating" } else { "idle" },
            false,
            vec![],
        ));
    }
    if let Some(active) = raw.get("boiler_status").and_then(Value::as_bool) {
        values.push(text(
            CapabilityKind::HvacAction,
            if active { "heating" } else { "idle" },
            false,
            vec![],
        ));
    }
}

fn controls(raw: &Value, values: &mut Vec<ObservedCapability>) {
    if let Some(value) = raw.get("floodlight").and_then(Value::as_str) {
        values.push(text(
            CapabilityKind::Enumeration,
            value,
            true,
            vec!["auto", "on", "off"],
        ));
    }
    if let Some(value) = raw.get("siren_status").and_then(Value::as_str) {
        values.push(boolean(CapabilityKind::Siren, value == "sound", false));
    }
    if let Some(value) = boolean_state(raw.get("monitoring")) {
        values.push(boolean(CapabilityKind::GenericBoolean, value, true));
    }
    if let Some(value) = boolean_state(raw.get("on")) {
        values.push(boolean(CapabilityKind::Switch, value, true));
    }
    if let Some(value) = raw.get("brightness").and_then(Value::as_f64) {
        values.push(number_writable(CapabilityKind::Brightness, value, "%"));
    }
}

fn schedule(raw: &Value, values: &mut Vec<ObservedCapability>) {
    if let Some(schedules) = raw.get("schedules").and_then(Value::as_array) {
        let options = schedules
            .iter()
            .filter_map(|schedule| schedule.get("name").and_then(Value::as_str))
            .collect::<Vec<_>>();
        if let Some(selected) = schedules
            .iter()
            .find(|schedule| schedule.get("selected").and_then(Value::as_bool) == Some(true))
            .and_then(|schedule| schedule.get("name"))
            .and_then(Value::as_str)
        {
            values.push(ObservedCapability {
                name: Some("Heating schedule".into()),
                kind: CapabilityKind::Enumeration,
                value: CapabilityValue::Text(selected.into()),
                unit: None,
                writable: false,
                options: options.into_iter().map(str::to_owned).collect(),
            });
        }
    }
}

fn number_any(raw: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter()
        .find_map(|key| raw.get(*key).and_then(Value::as_f64))
}
fn bool_any(raw: &Value, keys: &[&str]) -> Option<bool> {
    keys.iter()
        .find_map(|key| raw.get(*key).and_then(Value::as_bool))
}
fn boolean_state(value: Option<&Value>) -> Option<bool> {
    value.and_then(|value| {
        value.as_bool().or_else(|| match value.as_str()? {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        })
    })
}
fn signal_quality(value: i64) -> &'static str {
    if value >= 90 {
        "low"
    } else if value >= 76 {
        "medium"
    } else if value >= 60 {
        "high"
    } else {
        "full"
    }
}
fn number(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
    }
}
fn number_writable(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        writable: true,
        ..number(kind, value, unit)
    }
}
fn boolean(kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}
fn text(
    kind: CapabilityKind,
    value: &str,
    writable: bool,
    options: Vec<&str>,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable,
        options: options.into_iter().map(str::to_owned).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_weather_and_room_values() {
        let device = DeviceSnapshot {
            id: "room".into(),
            name: "Living room".into(),
            model: None,
            home_id: Some("home".into()),
            family: DeviceFamily::Room,
            raw: json!({"reachable":true,"therm_measured_temperature":20.5,"therm_setpoint_temperature":21.0,"therm_setpoint_mode":"schedule"}),
        };
        let values = observations(&device);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Temperature)
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::TargetTemperature && value.writable)
        );
    }
}
