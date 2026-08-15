use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::{
    CameraChannel, CameraDetectionKind, CameraDevice, CameraEvent, CameraEventKind,
    CameraRecordingMode,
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
    values
}

pub fn camera(device: &DeviceSnapshot) -> Option<CameraDevice> {
    if !matches!(
        device.model.as_deref(),
        Some("NACamera" | "NOC" | "NDB" | "NPC")
    ) {
        return None;
    }
    let online = device
        .raw
        .get("reachable")
        .and_then(Value::as_bool)
        .or_else(|| {
            device
                .raw
                .get("alim_status")
                .and_then(Value::as_i64)
                .map(|value| value == 2)
        })
        .unwrap_or(false);
    Some(CameraDevice {
        id: address(&device.id),
        name: device.name.clone(),
        model: device.model.clone().unwrap_or_else(|| "Camera".into()),
        integration: "netatmo".into(),
        live_stream_url: None,
        online,
        recording: device
            .raw
            .get("sd_status")
            .and_then(Value::as_i64)
            .is_some_and(|value| value == 1),
        recording_mode: if device
            .raw
            .get("sd_status")
            .and_then(Value::as_i64)
            .is_some_and(|value| value == 1)
        {
            CameraRecordingMode::Detections
        } else {
            CameraRecordingMode::Never
        },
        motion_detection: device
            .raw
            .get("monitoring")
            .and_then(|value| boolean_state(Some(value)))
            .unwrap_or(false),
        firmware: device.raw.get("firmware").map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string())
        }),
        ip_address: None,
        network_client_id: None,
        connected_to: Some("Netatmo Connect API".into()),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: false,
        microphone_enabled: false,
        last_seen: timestamp(&device.raw),
        channels: vec![CameraChannel {
            id: 0,
            name: "Snapshot".into(),
            width: 1280,
            height: 720,
            fps: 1,
        }],
    })
}

pub fn camera_event(raw: &Value, devices: &[DeviceSnapshot]) -> Option<CameraEvent> {
    let id = raw
        .get("id")
        .or_else(|| raw.get("event_id"))
        .and_then(Value::as_str)?;
    let camera_id = raw
        .get("camera_id")
        .or_else(|| raw.get("device_id"))
        .and_then(Value::as_str)?;
    let device = devices
        .iter()
        .find(|device| device.id == camera_id && camera(device).is_some())?;
    let event_type = raw
        .get("type")
        .or_else(|| raw.get("event_type"))
        .and_then(Value::as_str)?;
    let (kind, detections) = match event_type {
        "movement" | "motion" => (CameraEventKind::Motion, vec![]),
        "human" | "person" | "face" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Person],
        ),
        "animal" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Animal],
        ),
        "vehicle" | "car" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Vehicle],
        ),
        "package" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Package],
        ),
        "doorbell" | "incoming_call" => (CameraEventKind::Doorbell, vec![]),
        "connection" | "on" => (CameraEventKind::CameraConnected, vec![]),
        "disconnection" | "off" => (CameraEventKind::CameraDisconnected, vec![]),
        _ => return None,
    };
    let started_at = raw
        .get("time")
        .or_else(|| raw.get("timestamp"))
        .and_then(Value::as_i64)
        .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
        .unwrap_or_else(Utc::now);
    Some(CameraEvent {
        id: format!("netatmo:{id}"),
        camera_id: Some(address(camera_id)),
        camera_name: Some(device.name.clone()),
        kind,
        detections,
        score: None,
        started_at,
        ended_at: None,
        has_thumbnail: device.raw.get("vpn_url").is_some(),
        has_clip: false,
        source_type: "netatmo".into(),
    })
}

fn timestamp(raw: &Value) -> Option<DateTime<Utc>> {
    raw.get("last_status_store")
        .or_else(|| raw.get("last_seen"))
        .or_else(|| raw.pointer("/dashboard_data/time_utc"))
        .and_then(Value::as_i64)
        .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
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

    #[test]
    fn does_not_create_unknown_camera() {
        let device = DeviceSnapshot {
            id: "x".into(),
            name: "Unknown".into(),
            model: Some("future".into()),
            home_id: None,
            family: DeviceFamily::Module,
            raw: json!({"vpn_url":"https://example.test"}),
        };
        assert!(camera(&device).is_none());
    }

    #[test]
    fn maps_reported_camera_state_without_unadvertised_media_features() {
        let device = DeviceSnapshot {
            id: "camera".into(),
            name: "Garden".into(),
            model: Some("NOC".into()),
            home_id: Some("home".into()),
            family: DeviceFamily::Module,
            raw: json!({"reachable":true,"monitoring":"on","sd_status":1,"siren_status":"no_sound"}),
        };

        let camera = camera(&device).expect("known Netatmo camera");
        assert!(camera.motion_detection);
        assert!(camera.recording);
        assert!(!camera.has_smart_detect);
        assert!(!camera.has_speaker);
        assert!(camera.live_stream_url.is_none());
        assert!(
            observations(&device)
                .iter()
                .any(|value| value.kind == CapabilityKind::GenericBoolean
                    && value.value == CapabilityValue::Boolean(true)
                    && value.writable)
        );
        assert!(
            observations(&device)
                .iter()
                .any(|value| value.kind == CapabilityKind::Siren && !value.writable)
        );
    }
}
