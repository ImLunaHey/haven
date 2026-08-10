//! Native protocol boundary. Adapters own protocol details and emit only core capabilities.
pub mod generic_camera;
pub mod jellyfin;
pub mod local_sensors;
pub mod moon;
pub mod notifications;
pub mod nut;
pub mod open_meteo;
pub mod ping;
pub mod recipe_monitor;
pub mod rest;
pub mod service_monitor;
pub mod system_monitor;
pub mod unifi;
pub mod unifi_protect;
pub mod wake_on_lan;
use crate::domain::{CapabilityKind, CapabilityValue};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub enum NativeProtocol {
    Zigbee,
    Matter,
    Bluetooth,
    Mqtt,
}

#[derive(Debug, Clone)]
pub struct CapabilityObservation {
    pub protocol: NativeProtocol,
    pub address: String,
    pub endpoint: String,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub numeric_value: Option<f64>,
    pub boolean_value: Option<bool>,
    pub text_value: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredDevice {
    pub address: String,
    pub name: String,
    pub protocol: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub last_seen: DateTime<Utc>,
    pub rssi: Option<i16>,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ObservedCapability {
    pub name: Option<String>,
    pub kind: CapabilityKind,
    pub value: CapabilityValue,
    pub unit: Option<String>,
    pub writable: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdapterObservation {
    #[serde(default)]
    pub name: Option<String>,
    pub kind: CapabilityKind,
    pub value: CapabilityValue,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub writable: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdapterEvent {
    pub adapter: String,
    pub protocol: String,
    pub address: String,
    pub name: String,
    #[serde(default)]
    pub rssi: Option<i16>,
    pub observations: Vec<AdapterObservation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdapterCommand {
    pub command_id: uuid::Uuid,
    pub adapter: String,
    pub address: String,
    pub capability: CapabilityKind,
    pub value: CapabilityValue,
    pub timestamp: DateTime<Utc>,
}

impl AdapterEvent {
    pub fn validate(&self) -> bool {
        !self.adapter.trim().is_empty()
            && self.adapter.len() <= 80
            && !self.protocol.trim().is_empty()
            && self.protocol.len() <= 40
            && !self.address.trim().is_empty()
            && self.address.len() <= 200
            && !self.name.trim().is_empty()
            && self.name.len() <= 100
            && !self.observations.is_empty()
            && self.observations.len() <= 128
            && self.observations.iter().all(|observation| {
                observation
                    .name
                    .as_ref()
                    .is_none_or(|name| !name.trim().is_empty() && name.len() <= 80)
                    && observation
                        .unit
                        .as_ref()
                        .is_none_or(|unit| unit.len() <= 24)
                    && observation.options.len() <= 128
                    && observation.options.iter().all(|option| option.len() <= 100)
                    && match &observation.value {
                        CapabilityValue::Number(value) => value.is_finite(),
                        CapabilityValue::Text(value) => value.len() <= 4096,
                        CapabilityValue::TextList(values) => {
                            !values.is_empty()
                                && values.len() <= 32
                                && values.iter().all(|value| value.len() <= 128)
                        }
                        CapabilityValue::Boolean(_) => true,
                    }
            })
    }

    pub fn into_observations(self) -> Vec<ObservedCapability> {
        self.observations
            .into_iter()
            .map(|observation| ObservedCapability {
                name: observation.name,
                kind: observation.kind,
                value: observation.value,
                unit: observation.unit,
                writable: observation.writable,
                options: observation.options,
            })
            .collect()
    }
}

mod mqtt;
pub use mqtt::{MqttDiscoveryEntity, mqtt_discovery_entities, mqtt_discovery_entity};

pub trait IntegrationAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn protocol(&self) -> NativeProtocol;
}

/// Converts a numeric observation before state, history and automation evaluation.
pub fn convert_observation_unit(
    value: &CapabilityValue,
    from: Option<&str>,
    to: Option<&str>,
) -> Option<CapabilityValue> {
    let (Some(from), Some(to)) = (from, to) else {
        return Some(value.clone());
    };
    if from == to {
        return Some(value.clone());
    }
    let number = value.number()?;
    if is_temperature_unit(from) && is_temperature_unit(to) {
        let celsius = match from {
            "°C" | "C" => number,
            "°F" | "F" => (number - 32.0) * 5.0 / 9.0,
            "K" => number - 273.15,
            _ => return None,
        };
        let converted = match to {
            "°C" | "C" => celsius,
            "°F" | "F" => celsius * 9.0 / 5.0 + 32.0,
            "K" => celsius + 273.15,
            _ => return None,
        };
        return converted
            .is_finite()
            .then_some(CapabilityValue::Number(converted));
    }
    let (from_dimension, from_factor) = linear_unit(from)?;
    let (to_dimension, to_factor) = linear_unit(to)?;
    if from_dimension != to_dimension {
        return None;
    }
    let converted = number * from_factor / to_factor;
    converted
        .is_finite()
        .then_some(CapabilityValue::Number(converted))
}

fn is_temperature_unit(unit: &str) -> bool {
    matches!(unit, "°C" | "C" | "°F" | "F" | "K")
}

fn linear_unit(unit: &str) -> Option<(&'static str, f64)> {
    Some(match unit.trim() {
        "%" => ("ratio", 0.01),
        "Pa" => ("pressure", 1.0),
        "hPa" | "mbar" => ("pressure", 100.0),
        "kPa" => ("pressure", 1_000.0),
        "bar" => ("pressure", 100_000.0),
        "mmHg" => ("pressure", 133.322_387_415),
        "W" => ("power", 1.0),
        "kW" => ("power", 1_000.0),
        "MW" => ("power", 1_000_000.0),
        "Wh" => ("energy", 1.0),
        "kWh" => ("energy", 1_000.0),
        "MWh" => ("energy", 1_000_000.0),
        "V" => ("voltage", 1.0),
        "mV" => ("voltage", 0.001),
        "A" => ("current", 1.0),
        "mA" => ("current", 0.001),
        "Hz" => ("frequency", 1.0),
        "kHz" => ("frequency", 1_000.0),
        "MHz" => ("frequency", 1_000_000.0),
        "mm" => ("length", 0.001),
        "cm" => ("length", 0.01),
        "m" => ("length", 1.0),
        "km" => ("length", 1_000.0),
        "in" => ("length", 0.0254),
        "ft" => ("length", 0.3048),
        "mi" => ("length", 1_609.344),
        "m/s" => ("speed", 1.0),
        "km/h" => ("speed", 1.0 / 3.6),
        "mph" => ("speed", 0.44704),
        "mL" => ("volume", 0.001),
        "L" | "l" => ("volume", 1.0),
        "m³" | "m3" => ("volume", 1_000.0),
        "gal" => ("volume", 3.785_411_784),
        "g" => ("mass", 0.001),
        "kg" => ("mass", 1.0),
        "lb" => ("mass", 0.453_592_37),
        "oz" => ("mass", 0.028_349_523_125),
        "B" => ("data", 1.0),
        "kB" => ("data", 1_000.0),
        "MB" => ("data", 1_000_000.0),
        "GB" => ("data", 1_000_000_000.0),
        "KiB" => ("data", 1_024.0),
        "MiB" => ("data", 1_048_576.0),
        "GiB" => ("data", 1_073_741_824.0),
        "s" => ("duration", 1.0),
        "min" => ("duration", 60.0),
        "h" => ("duration", 3_600.0),
        "d" => ("duration", 86_400.0),
        "ppm" => ("concentration_ppm", 1.0),
        "ppb" => ("concentration_ppb", 1.0),
        "µg/m³" | "ug/m3" => ("mass_concentration", 1.0),
        "mg/m³" | "mg/m3" => ("mass_concentration", 1_000.0),
        "lx" => ("illuminance", 1.0),
        "dB" => ("sound", 1.0),
        "°" => ("angle", 1.0),
        "rad" => ("angle", 180.0 / std::f64::consts::PI),
        _ => return None,
    })
}

/// Converts common Zigbee2MQTT state keys into Haven's protocol-independent model.
pub fn zigbee2mqtt_observations(payload: &serde_json::Value) -> Vec<ObservedCapability> {
    let Some(object) = payload.as_object() else {
        return vec![];
    };
    object
        .iter()
        .filter_map(|(key, value)| {
            let (kind, unit, value, writable) = match key.as_str() {
                "temperature" | "local_temperature" => (
                    CapabilityKind::Temperature,
                    Some("°C"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "humidity" => (
                    CapabilityKind::Humidity,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "pressure" => (
                    CapabilityKind::Pressure,
                    Some("hPa"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "illuminance" | "illuminance_lux" => (
                    CapabilityKind::Illuminance,
                    Some("lx"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "battery" => (
                    CapabilityKind::Battery,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "voltage" => (
                    CapabilityKind::Voltage,
                    Some("V"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "current" => (
                    CapabilityKind::Current,
                    Some("A"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "power" => (
                    CapabilityKind::Power,
                    Some("W"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "energy" => (
                    CapabilityKind::Energy,
                    Some("kWh"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "linkquality" => (
                    CapabilityKind::SignalStrength,
                    Some("lqi"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "co2" => (
                    CapabilityKind::CarbonDioxide,
                    Some("ppm"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "voc" | "voc_index" => (
                    CapabilityKind::VolatileOrganicCompoundsParts,
                    Some("ppb"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "pm25" => (
                    CapabilityKind::Pm25,
                    Some("µg/m³"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "pm10" => (
                    CapabilityKind::Pm10,
                    Some("µg/m³"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "occupancy" => (CapabilityKind::Occupancy, None, mqtt_boolean(value)?, false),
                "presence" => (CapabilityKind::Presence, None, mqtt_boolean(value)?, false),
                "contact" => (CapabilityKind::Contact, None, mqtt_boolean(value)?, false),
                "water_leak" => (
                    CapabilityKind::MoistureDetected,
                    None,
                    mqtt_boolean(value)?,
                    false,
                ),
                "smoke" => (CapabilityKind::Smoke, None, mqtt_boolean(value)?, false),
                "gas" => (
                    CapabilityKind::GasDetected,
                    None,
                    mqtt_boolean(value)?,
                    false,
                ),
                "carbon_monoxide" => (
                    CapabilityKind::CarbonMonoxide,
                    None,
                    mqtt_boolean(value)?,
                    false,
                ),
                "tamper" => (CapabilityKind::Tamper, None, mqtt_boolean(value)?, false),
                "state" => (CapabilityKind::Switch, None, mqtt_boolean(value)?, true),
                "brightness" => (
                    CapabilityKind::Brightness,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()? / 2.54),
                    true,
                ),
                "position" => (
                    CapabilityKind::CoverPosition,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "tilt" => (
                    CapabilityKind::CoverTilt,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "color_temp" => (
                    CapabilityKind::ColorTemperature,
                    Some("mired"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "color_hue" => (
                    CapabilityKind::ColorHue,
                    Some("°"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "color_saturation" => (
                    CapabilityKind::ColorSaturation,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "occupied_heating_setpoint" => (
                    CapabilityKind::TargetTemperature,
                    Some("°C"),
                    CapabilityValue::Number(value.as_f64()?),
                    true,
                ),
                "pi_heating_demand" => (
                    CapabilityKind::ValvePosition,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?),
                    false,
                ),
                "system_mode" => (
                    CapabilityKind::HvacMode,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    true,
                ),
                "running_state" => (
                    CapabilityKind::HvacAction,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    false,
                ),
                "fan_mode" => (
                    CapabilityKind::FanPresetMode,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    true,
                ),
                "percentage" => (
                    CapabilityKind::FanPercentage,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?.clamp(0.0, 100.0)),
                    true,
                ),
                "oscillation" => (
                    CapabilityKind::FanOscillating,
                    None,
                    mqtt_boolean(value)?,
                    true,
                ),
                "direction" => (
                    CapabilityKind::FanDirection,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    true,
                ),
                "target_humidity" | "humidity_setpoint" => (
                    CapabilityKind::TargetHumidity,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?.clamp(0.0, 100.0)),
                    true,
                ),
                "valve_position" => (
                    CapabilityKind::ValvePosition,
                    Some("%"),
                    CapabilityValue::Number(value.as_f64()?.clamp(0.0, 100.0)),
                    true,
                ),
                "effect" => (
                    CapabilityKind::Effect,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    true,
                ),
                "action" => (
                    CapabilityKind::ButtonEvent,
                    None,
                    CapabilityValue::Text(value.as_str()?.into()),
                    false,
                ),
                "lock" => (
                    CapabilityKind::Lock,
                    None,
                    CapabilityValue::Boolean(matches!(
                        value.as_str()?.to_ascii_lowercase().as_str(),
                        "lock" | "locked"
                    )),
                    true,
                ),
                _ => return None,
            };
            Some(ObservedCapability {
                name: None,
                kind,
                value,
                unit: unit.map(str::to_owned),
                writable,
                options: vec![],
            })
        })
        .collect()
}

fn mqtt_boolean(value: &serde_json::Value) -> Option<CapabilityValue> {
    Some(CapabilityValue::Boolean(match value {
        serde_json::Value::Bool(value) => *value,
        serde_json::Value::String(value) => matches!(
            value.to_ascii_lowercase().as_str(),
            "on" | "true" | "open" | "occupied" | "detected"
        ),
        serde_json::Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        _ => return None,
    }))
}

/// Maps standard Zigbee Cluster Library attributes without an MQTT bridge.
pub fn zigbee_cluster_capability(cluster: u16, attribute: u16) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0001, 0x0021) => Some(CapabilityKind::Battery),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x0300, 0x0007) => Some(CapabilityKind::ColorTemperature),
        (0x0500, 0x0002) => Some(CapabilityKind::Contact),
        (0x0702, 0x0000) => Some(CapabilityKind::Energy),
        (0x0B04, 0x0505) => Some(CapabilityKind::Voltage),
        (0x0B04, 0x0508) => Some(CapabilityKind::Current),
        (0x0B04, 0x050B) => Some(CapabilityKind::Power),
        _ => None,
    }
}

/// Maps Matter clusters to the same protocol-independent capability model.
pub fn matter_cluster_capability(cluster: u32, attribute: u32) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0404, 0x0000) => Some(CapabilityKind::VolumeFlowRate),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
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

pub fn matter_attribute_observation(
    cluster: u32,
    attribute: u32,
    value: &matter_codec::Value,
) -> Option<ObservedCapability> {
    let kind = matter_cluster_capability(cluster, attribute)?;
    let numeric = || match value {
        matter_codec::Value::Uint(value) => Some(*value as f64),
        matter_codec::Value::Int(value) => Some(*value as f64),
        matter_codec::Value::Float(value) => Some(f64::from(*value)),
        matter_codec::Value::Double(value) => Some(*value),
        _ => None,
    };
    let (value, unit, options) = match kind {
        CapabilityKind::Switch | CapabilityKind::GenericBoolean => (
            CapabilityValue::Boolean(match value {
                matter_codec::Value::Bool(value) => *value,
                matter_codec::Value::Uint(value) => *value != 0,
                _ => return None,
            }),
            None,
            vec![],
        ),
        CapabilityKind::Occupancy => (
            CapabilityValue::Boolean(match value {
                matter_codec::Value::Uint(value) => value & 1 != 0,
                _ => return None,
            }),
            None,
            vec![],
        ),
        CapabilityKind::Temperature | CapabilityKind::TargetTemperature => (
            CapabilityValue::Number(numeric()? / 100.0),
            Some("°C".into()),
            vec![],
        ),
        CapabilityKind::Humidity => (
            CapabilityValue::Number(numeric()? / 100.0),
            Some("%".into()),
            vec![],
        ),
        CapabilityKind::Battery => (
            CapabilityValue::Number(numeric()? / 2.0),
            Some("%".into()),
            vec![],
        ),
        CapabilityKind::Brightness => (
            CapabilityValue::Number((numeric()? * 100.0 / 254.0).clamp(0.0, 100.0)),
            Some("%".into()),
            vec![],
        ),
        CapabilityKind::Illuminance => {
            let encoded = numeric()?;
            if encoded <= 0.0 || encoded >= 65_535.0 {
                return None;
            }
            (
                CapabilityValue::Number(10_f64.powf((encoded - 1.0) / 10_000.0)),
                Some("lx".into()),
                vec![],
            )
        }
        CapabilityKind::Lock => (
            CapabilityValue::Boolean(matches!(value, matter_codec::Value::Uint(1))),
            None,
            vec![],
        ),
        CapabilityKind::AirQuality => {
            let rating = match value {
                matter_codec::Value::Uint(1) => "good",
                matter_codec::Value::Uint(2) => "fair",
                matter_codec::Value::Uint(3) => "moderate",
                matter_codec::Value::Uint(4) => "poor",
                matter_codec::Value::Uint(5) => "very_poor",
                matter_codec::Value::Uint(6) => "extremely_poor",
                _ => "unknown",
            };
            (
                CapabilityValue::Text(rating.into()),
                None,
                vec![
                    "good".into(),
                    "fair".into(),
                    "moderate".into(),
                    "poor".into(),
                    "very_poor".into(),
                    "extremely_poor".into(),
                ],
            )
        }
        CapabilityKind::ColorTemperature => (
            CapabilityValue::Number(numeric()?),
            Some("mired".into()),
            vec![],
        ),
        CapabilityKind::Pressure => (
            CapabilityValue::Number(numeric()?),
            Some("kPa".into()),
            vec![],
        ),
        CapabilityKind::VolumeFlowRate => (
            CapabilityValue::Number(numeric()? / 10.0),
            Some("m³/h".into()),
            vec![],
        ),
        CapabilityKind::Voltage => (
            CapabilityValue::Number(numeric()? / 1_000.0),
            Some("V".into()),
            vec![],
        ),
        CapabilityKind::Current => (
            CapabilityValue::Number(numeric()? / 1_000.0),
            Some("A".into()),
            vec![],
        ),
        CapabilityKind::Power | CapabilityKind::ReactivePower | CapabilityKind::ApparentPower => (
            CapabilityValue::Number(numeric()? / 1_000.0),
            Some("W".into()),
            vec![],
        ),
        CapabilityKind::Frequency => (
            CapabilityValue::Number(numeric()? / 1_000.0),
            Some("Hz".into()),
            vec![],
        ),
        CapabilityKind::PowerFactor => (CapabilityValue::Number(numeric()? / 100.0), None, vec![]),
        _ => return None,
    };
    Some(ObservedCapability {
        name: None,
        writable: matches!(
            kind,
            CapabilityKind::Switch
                | CapabilityKind::Brightness
                | CapabilityKind::Lock
                | CapabilityKind::TargetTemperature
        ),
        kind,
        value,
        unit,
        options,
    })
}

/// Maps BTHome v2 object identifiers received directly from BLE advertisements.
mod bthome;
pub use bthome::{bthome_object_capability, decode_bthome_v2, decode_bthome_v2_encrypted};

#[cfg(test)]
mod tests;
