use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    domain::{CameraChannel, CameraDevice, CameraRecordingMode, CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const INFO: &str = "sdm.devices.traits.Info";
const CONNECTIVITY: &str = "sdm.devices.traits.Connectivity";
const TEMPERATURE: &str = "sdm.devices.traits.Temperature";
const HUMIDITY: &str = "sdm.devices.traits.Humidity";
const THERMOSTAT_MODE: &str = "sdm.devices.traits.ThermostatMode";
const HVAC: &str = "sdm.devices.traits.ThermostatHvac";
const ECO: &str = "sdm.devices.traits.ThermostatEco";
const SETPOINT: &str = "sdm.devices.traits.ThermostatTemperatureSetpoint";
const LIVE_STREAM: &str = "sdm.devices.traits.CameraLiveStream";
const EVENT_IMAGE: &str = "sdm.devices.traits.CameraEventImage";

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceSnapshot {
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: String,
    #[serde(default)]
    pub traits: Map<String, Value>,
}

impl DeviceSnapshot {
    pub fn id(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }

    pub fn display_name(&self) -> String {
        self.traits
            .get(INFO)
            .and_then(|value| value.get("customName"))
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| model(&self.device_type).into())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: String,
    pub params: Value,
}

pub fn device_address(id: &str) -> String {
    format!("nest:{id}")
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    if let Some(status) = text(device, CONNECTIVITY, "status") {
        values.push(boolean(
            CapabilityKind::Connectivity,
            status.eq_ignore_ascii_case("ONLINE"),
            false,
        ));
    }
    if let Some(value) = number(device, TEMPERATURE, "ambientTemperatureCelsius") {
        values.push(numeric(
            CapabilityKind::Temperature,
            value,
            Some("°C"),
            false,
        ));
    }
    if let Some(value) = number(device, HUMIDITY, "ambientHumidityPercent") {
        values.push(numeric(CapabilityKind::Humidity, value, Some("%"), false));
    }
    if let Some(value) = text(device, THERMOSTAT_MODE, "mode") {
        values.push(ObservedCapability {
            name: None,
            kind: CapabilityKind::HvacMode,
            value: CapabilityValue::Text(value.to_ascii_lowercase()),
            unit: None,
            writable: supported_modes(device).len() > 1,
            options: supported_modes(device),
        });
    }
    if let Some(value) = text(device, HVAC, "status") {
        values.push(ObservedCapability {
            name: None,
            kind: CapabilityKind::HvacAction,
            value: CapabilityValue::Text(value.to_ascii_lowercase()),
            unit: None,
            writable: false,
            options: vec![],
        });
    }
    if let Some(value) = text(device, ECO, "mode") {
        values.push(ObservedCapability {
            name: None,
            kind: CapabilityKind::ClimatePreset,
            value: CapabilityValue::Text(if value == "MANUAL_ECO" { "eco" } else { "none" }.into()),
            unit: None,
            writable: true,
            options: vec!["none".into(), "eco".into()],
        });
    }
    if let Some(value) = number(device, SETPOINT, "heatCelsius") {
        let kind = if number(device, SETPOINT, "coolCelsius").is_some() {
            CapabilityKind::TargetTemperatureLow
        } else {
            CapabilityKind::TargetTemperature
        };
        values.push(numeric(kind, value, Some("°C"), true));
    }
    if let Some(value) = number(device, SETPOINT, "coolCelsius") {
        let kind = if number(device, SETPOINT, "heatCelsius").is_some() {
            CapabilityKind::TargetTemperatureHigh
        } else {
            CapabilityKind::TargetTemperature
        };
        values.push(numeric(kind, value, Some("°C"), true));
    }
    values
}

pub fn command(
    device: &DeviceSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    match (kind, value) {
        (CapabilityKind::HvacMode, CapabilityValue::Text(mode)) => {
            let mode = mode.to_ascii_uppercase();
            supported_modes(device)
                .iter()
                .any(|supported| supported.eq_ignore_ascii_case(&mode))
                .then(|| Command {
                    name: "sdm.devices.commands.ThermostatMode.SetMode".into(),
                    params: json!({"mode": mode}),
                })
        }
        (CapabilityKind::ClimatePreset, CapabilityValue::Text(preset)) => {
            let mode = match preset.as_str() {
                "eco" => "MANUAL_ECO",
                "none" => "OFF",
                _ => return None,
            };
            Some(Command {
                name: "sdm.devices.commands.ThermostatEco.SetMode".into(),
                params: json!({"mode": mode}),
            })
        }
        (CapabilityKind::TargetTemperature, CapabilityValue::Number(value)) => {
            let mode = text(device, THERMOSTAT_MODE, "mode")?;
            let (name, key) = match mode {
                "HEAT" | "HEATCOOL" => ("ThermostatTemperatureSetpoint.SetHeat", "heatCelsius"),
                "COOL" => ("ThermostatTemperatureSetpoint.SetCool", "coolCelsius"),
                _ => return None,
            };
            Some(Command {
                name: format!("sdm.devices.commands.{name}"),
                params: json!({key: value}),
            })
        }
        (CapabilityKind::TargetTemperatureHigh, CapabilityValue::Number(value))
            if text(device, THERMOSTAT_MODE, "mode") == Some("HEATCOOL") =>
        {
            let heat = number(device, SETPOINT, "heatCelsius")?;
            Some(Command {
                name: "sdm.devices.commands.ThermostatTemperatureSetpoint.SetRange".into(),
                params: json!({"heatCelsius": heat, "coolCelsius": value}),
            })
        }
        (CapabilityKind::TargetTemperatureLow, CapabilityValue::Number(value))
            if text(device, THERMOSTAT_MODE, "mode") == Some("HEATCOOL") =>
        {
            let cool = number(device, SETPOINT, "coolCelsius")?;
            Some(Command {
                name: "sdm.devices.commands.ThermostatTemperatureSetpoint.SetRange".into(),
                params: json!({"heatCelsius": value, "coolCelsius": cool}),
            })
        }
        _ => None,
    }
}

pub fn camera(device: &DeviceSnapshot) -> Option<CameraDevice> {
    if !device.traits.contains_key(LIVE_STREAM)
        && !device.traits.contains_key(EVENT_IMAGE)
        && !device
            .traits
            .keys()
            .any(|name| name.starts_with("sdm.devices.traits.Camera"))
        && !device
            .traits
            .contains_key("sdm.devices.traits.DoorbellChime")
    {
        return None;
    }
    let resolution = device
        .traits
        .get(LIVE_STREAM)
        .and_then(|value| value.get("maxVideoResolution"));
    let width = resolution
        .and_then(|value| value.get("width"))
        .and_then(Value::as_u64)
        .unwrap_or(1920) as u32;
    let height = resolution
        .and_then(|value| value.get("height"))
        .and_then(Value::as_u64)
        .unwrap_or(1080) as u32;
    let online = text(device, CONNECTIVITY, "status") == Some("ONLINE");
    Some(CameraDevice {
        id: device_address(device.id()),
        name: device.display_name(),
        model: model(&device.device_type).into(),
        integration: "nest".into(),
        live_stream_url: None,
        online,
        recording: device.traits.contains_key(EVENT_IMAGE),
        recording_mode: if device.traits.contains_key(EVENT_IMAGE) {
            CameraRecordingMode::Detections
        } else {
            CameraRecordingMode::Never
        },
        motion_detection: device
            .traits
            .contains_key("sdm.devices.traits.CameraMotion"),
        firmware: None,
        ip_address: None,
        network_client_id: None,
        connected_to: Some("Google Device Access".into()),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: device
            .traits
            .contains_key("sdm.devices.traits.CameraPerson")
            || device
                .traits
                .contains_key("sdm.devices.traits.CameraMotion"),
        has_package_camera: device
            .traits
            .contains_key("sdm.devices.traits.CameraClipPreview"),
        has_speaker: false,
        microphone_enabled: false,
        last_seen: online.then(chrono::Utc::now),
        channels: vec![CameraChannel {
            id: 0,
            name: "Event images".into(),
            width,
            height,
            fps: 1,
        }],
    })
}

fn supported_modes(device: &DeviceSnapshot) -> Vec<String> {
    device
        .traits
        .get(THERMOSTAT_MODE)
        .and_then(|value| value.get("availableModes"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|value| value.to_ascii_lowercase())
        .collect()
}

fn text<'a>(device: &'a DeviceSnapshot, trait_name: &str, key: &str) -> Option<&'a str> {
    device.traits.get(trait_name)?.get(key)?.as_str()
}

fn number(device: &DeviceSnapshot, trait_name: &str, key: &str) -> Option<f64> {
    device.traits.get(trait_name)?.get(key)?.as_f64()
}

fn numeric(
    kind: CapabilityKind,
    value: f64,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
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

fn model(device_type: &str) -> &str {
    device_type.rsplit('.').next().unwrap_or("Nest device")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn thermostat() -> DeviceSnapshot {
        serde_json::from_value(json!({
            "name": "enterprises/a/devices/device-1",
            "type": "sdm.devices.types.THERMOSTAT",
            "traits": {
                "sdm.devices.traits.Info": {"customName": "Hall thermostat"},
                "sdm.devices.traits.Connectivity": {"status": "ONLINE"},
                "sdm.devices.traits.Temperature": {"ambientTemperatureCelsius": 20.5},
                "sdm.devices.traits.Humidity": {"ambientHumidityPercent": 48},
                "sdm.devices.traits.ThermostatMode": {"mode": "HEAT", "availableModes": ["OFF", "HEAT"]},
                "sdm.devices.traits.ThermostatHvac": {"status": "HEATING"},
                "sdm.devices.traits.ThermostatTemperatureSetpoint": {"heatCelsius": 21.0}
            }
        })).unwrap()
    }

    #[test]
    fn maps_only_advertised_thermostat_traits() {
        let values = observations(&thermostat());
        assert!(
            values
                .iter()
                .any(|item| item.kind == CapabilityKind::Temperature)
        );
        assert!(
            values
                .iter()
                .any(|item| item.kind == CapabilityKind::HvacMode && item.writable)
        );
        assert!(
            !values
                .iter()
                .any(|item| item.kind == CapabilityKind::ClimatePreset)
        );
    }

    #[test]
    fn maps_temperature_and_mode_commands() {
        let device = thermostat();
        let heat = command(
            &device,
            &CapabilityKind::TargetTemperature,
            &CapabilityValue::Number(22.0),
        )
        .unwrap();
        assert!(heat.name.ends_with("SetHeat"));
        let off = command(
            &device,
            &CapabilityKind::HvacMode,
            &CapabilityValue::Text("off".into()),
        )
        .unwrap();
        assert_eq!(off.params, json!({"mode":"OFF"}));
    }
}
