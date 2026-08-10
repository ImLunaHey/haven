use super::ObservedCapability;
use crate::domain::{CapabilityKind, CapabilityValue};

#[derive(Debug, Clone)]
pub struct MqttDiscoveryEntity {
    pub address: String,
    pub name: String,
    pub state_topic: Option<String>,
    pub metadata_topic: Option<String>,
    pub command_topic: Option<String>,
    pub availability_topic: Option<String>,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub options: Vec<String>,
    value_field: Option<String>,
    payload_on: String,
    payload_off: String,
    numeric_multiplier: f64,
    command_payload: Option<String>,
    command_topics: std::collections::HashMap<String, String>,
    command_payloads: std::collections::HashMap<String, String>,
    segment_ids: std::collections::HashMap<String, String>,
    payload_available: String,
    payload_not_available: String,
}

mod discovery;
pub use discovery::{mqtt_discovery_entities, mqtt_discovery_entity};

impl MqttDiscoveryEntity {
    pub fn segment_observation(&mut self, payload: &[u8]) -> Option<ObservedCapability> {
        if self.kind != CapabilityKind::VacuumAreas {
            return None;
        }
        let segments = serde_json::from_slice::<serde_json::Value>(payload)
            .ok()?
            .get("segments")?
            .as_object()?
            .iter()
            .filter_map(|(id, name)| {
                name.as_str()
                    .filter(|name| !name.trim().is_empty() && name.len() <= 128)
                    .map(|name| (name.to_string(), id.to_string()))
            })
            .collect::<std::collections::HashMap<_, _>>();
        if segments.is_empty() || segments.len() > 128 {
            return None;
        }
        let mut options = segments.keys().cloned().collect::<Vec<_>>();
        options.sort();
        self.options = options.clone();
        self.segment_ids = segments;
        Some(ObservedCapability {
            name: None,
            kind: CapabilityKind::VacuumAreas,
            value: CapabilityValue::TextList(vec![options[0].clone()]),
            unit: None,
            writable: self.writable(),
            options,
        })
    }

    pub fn writable(&self) -> bool {
        self.command_topic.is_some() || !self.command_topics.is_empty()
    }

    pub fn command_topic_for(&self, value: &CapabilityValue) -> Option<&str> {
        if let CapabilityValue::Text(command) = value
            && let Some(topic) = self.command_topics.get(command)
        {
            return Some(topic);
        }
        self.command_topic.as_deref()
    }

    pub fn availability(&self, payload: &[u8]) -> Option<bool> {
        let payload = std::str::from_utf8(payload).ok()?.trim();
        if payload.eq_ignore_ascii_case(&self.payload_available) {
            Some(true)
        } else if payload.eq_ignore_ascii_case(&self.payload_not_available) {
            Some(false)
        } else {
            None
        }
    }

    pub fn observation(&self, payload: &[u8]) -> Option<ObservedCapability> {
        let raw = mqtt_state_value(payload, self.value_field.as_deref())?;
        let value = match mqtt_kind_value_type(&self.kind) {
            MqttValueType::Auto => match raw {
                serde_json::Value::Bool(value) => CapabilityValue::Boolean(value),
                serde_json::Value::Number(value) => CapabilityValue::Number(value.as_f64()?),
                serde_json::Value::String(value) => value
                    .parse::<f64>()
                    .map(CapabilityValue::Number)
                    .unwrap_or(CapabilityValue::Text(value)),
                serde_json::Value::Array(values)
                    if values.iter().all(serde_json::Value::is_string) =>
                {
                    CapabilityValue::TextList(
                        values
                            .into_iter()
                            .filter_map(|value| value.as_str().map(str::to_owned))
                            .collect(),
                    )
                }
                value => CapabilityValue::Text(value.to_string()),
            },
            MqttValueType::Boolean => CapabilityValue::Boolean(mqtt_state_boolean(
                &raw,
                &self.payload_on,
                &self.payload_off,
                &self.kind,
            )?),
            MqttValueType::Number => CapabilityValue::Number(
                match raw {
                    serde_json::Value::Number(value) => value.as_f64()?,
                    serde_json::Value::String(value) => value.parse().ok()?,
                    _ => return None,
                } * self.numeric_multiplier,
            ),
            MqttValueType::Text => CapabilityValue::Text(match raw {
                serde_json::Value::String(value) => value,
                value => value.to_string(),
            }),
        };
        Some(ObservedCapability {
            name: None,
            kind: self.kind.clone(),
            value,
            unit: self.unit.clone(),
            writable: self.writable(),
            options: self.options.clone(),
        })
    }

    pub fn command_payload(&self, value: &CapabilityValue) -> Option<Vec<u8>> {
        if let Some(payload) = &self.command_payload {
            return Some(payload.as_bytes().to_vec());
        }
        let text = match value {
            CapabilityValue::Boolean(value) => {
                if *value {
                    &self.payload_on
                } else {
                    &self.payload_off
                }
            }
            CapabilityValue::Number(value) if value.is_finite() => {
                let raw = value / self.numeric_multiplier;
                let raw = if self.numeric_multiplier == 1.0 {
                    raw
                } else {
                    raw.round()
                };
                return Some(raw.to_string().into_bytes());
            }
            CapabilityValue::Text(value) => self.command_payloads.get(value).unwrap_or(value),
            CapabilityValue::TextList(values) => {
                let segment_ids = values
                    .iter()
                    .map(|value| {
                        self.segment_ids
                            .get(value)
                            .cloned()
                            .or_else(|| self.segment_ids.is_empty().then(|| value.clone()))
                    })
                    .collect::<Option<Vec<_>>>()?;
                return serde_json::to_vec(&segment_ids).ok();
            }
            _ => return None,
        };
        Some(text.as_bytes().to_vec())
    }
}

#[derive(Clone, Copy)]
enum MqttValueType {
    Auto,
    Boolean,
    Number,
    Text,
}

fn mqtt_component_kind(component: &str, device_class: Option<&str>) -> Option<CapabilityKind> {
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

fn mqtt_kind_value_type(kind: &CapabilityKind) -> MqttValueType {
    if matches!(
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
    ) {
        MqttValueType::Boolean
    } else if matches!(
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
            | CapabilityKind::Acceleration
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
    ) {
        MqttValueType::Number
    } else if matches!(kind, CapabilityKind::Raw) {
        MqttValueType::Auto
    } else {
        MqttValueType::Text
    }
}

fn mqtt_value_field(template: &str) -> Option<String> {
    let start = template.find("value_json.")? + "value_json.".len();
    let field = template[start..]
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>();
    (!field.is_empty()).then_some(field)
}

fn mqtt_state_value(payload: &[u8], field: Option<&str>) -> Option<serde_json::Value> {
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

fn mqtt_state_boolean(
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
