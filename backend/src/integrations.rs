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
mod tests {
    use super::*;

    #[test]
    fn native_protocols_normalise_to_core_capabilities() {
        assert!(matches!(
            zigbee_cluster_capability(0x0402, 0),
            Some(CapabilityKind::Temperature)
        ));
        assert!(matches!(
            zigbee_cluster_capability(0x0300, 0x0007),
            Some(CapabilityKind::ColorTemperature)
        ));
        assert!(matches!(
            matter_cluster_capability(0x0406, 0),
            Some(CapabilityKind::Occupancy)
        ));
        assert!(matches!(
            bthome_object_capability(0x12),
            Some(CapabilityKind::CarbonDioxide)
        ));
    }

    #[test]
    fn matter_attributes_use_human_units_and_writable_capabilities() {
        let temperature = matter_attribute_observation(0x0402, 0, &matter_codec::Value::Int(2_215))
            .expect("temperature observation");
        assert_eq!(temperature.kind, CapabilityKind::Temperature);
        assert_eq!(temperature.value, CapabilityValue::Number(22.15));
        assert_eq!(temperature.unit.as_deref(), Some("°C"));
        assert!(!temperature.writable);

        let level = matter_attribute_observation(0x0008, 0, &matter_codec::Value::Uint(127))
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
    fn matter_power_source_is_battery_not_instantaneous_power() {
        let battery = matter_attribute_observation(0x002F, 0x000C, &matter_codec::Value::Uint(150))
            .expect("battery observation");
        assert_eq!(battery.kind, CapabilityKind::Battery);
        assert_eq!(battery.value, CapabilityValue::Number(75.0));
    }

    #[test]
    fn converts_compatible_observation_units() {
        let fahrenheit =
            convert_observation_unit(&CapabilityValue::Number(77.0), Some("°F"), Some("°C"))
                .expect("temperature conversion");
        assert!(
            fahrenheit
                .number()
                .is_some_and(|value| (value - 25.0).abs() < 1e-9)
        );
        assert_eq!(
            convert_observation_unit(&CapabilityValue::Number(2.4), Some("kW"), Some("W")),
            Some(CapabilityValue::Number(2400.0))
        );
        assert_eq!(
            convert_observation_unit(&CapabilityValue::Number(101.3), Some("kPa"), Some("hPa")),
            Some(CapabilityValue::Number(1013.0))
        );
    }

    #[test]
    fn rejects_incompatible_or_non_numeric_unit_conversion() {
        assert!(
            convert_observation_unit(&CapabilityValue::Number(2.0), Some("kW"), Some("°C"))
                .is_none()
        );
        assert!(
            convert_observation_unit(&CapabilityValue::Text("on".into()), Some("W"), Some("kW"))
                .is_none()
        );
    }

    #[test]
    fn parses_home_assistant_mqtt_sensor_discovery_and_json_state() {
        let entity = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/sensor/lounge/temperature/config",
                r#"{"name":"Lounge temperature","unique_id":"lounge_temp","state_topic":"flat/lounge","device_class":"temperature","unit_of_measurement":"°C","value_template":"{{ value_json.temperature }}"}"#.as_bytes(),
            )
            .expect("valid discovery config");
        assert_eq!(entity.address, "mqtt:lounge_temp");
        assert!(matches!(entity.kind, CapabilityKind::Temperature));
        let observed = entity
            .observation(br#"{"temperature":22.4}"#)
            .expect("numeric observation");
        assert_eq!(observed.value, CapabilityValue::Number(22.4));
        assert_eq!(observed.unit.as_deref(), Some("°C"));
    }

    #[test]
    fn parses_home_assistant_mqtt_switch_and_encodes_commands() {
        let entity = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/switch/floor_lamp/config",
                br#"{"name":"Floor lamp","uniq_id":"floor_lamp","stat_t":"flat/lamp/state","cmd_t":"flat/lamp/set","pl_on":"1","pl_off":"0"}"#,
            )
            .expect("valid switch discovery");
        let on = entity.observation(b"1").expect("on observation");
        assert_eq!(on.value, CapabilityValue::Boolean(true));
        assert!(on.writable);
        assert_eq!(
            entity.command_payload(&CapabilityValue::Boolean(false)),
            Some(b"0".to_vec())
        );
    }

    #[test]
    fn parses_multi_property_mqtt_light_and_scales_brightness() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/light/lounge/main/config",
                br#"{"name":"Lounge light","unique_id":"lounge_light","state_topic":"flat/light/state","command_topic":"flat/light/set","brightness_state_topic":"flat/light/brightness","brightness_command_topic":"flat/light/brightness/set","brightness_scale":255}"#,
            );

        assert_eq!(entities.len(), 2);
        assert!(
            entities
                .iter()
                .all(|entity| entity.address == "mqtt:lounge_light")
        );
        assert!(
            entities
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::Switch))
        );
        let brightness = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::Brightness))
            .expect("brightness entity");
        let observed = brightness.observation(b"128").expect("brightness state");
        assert!(
            observed
                .value
                .number()
                .is_some_and(|value| (value - 50.196).abs() < 0.001)
        );
        assert_eq!(
            brightness.command_payload(&CapabilityValue::Number(75.0)),
            Some(b"191".to_vec())
        );
    }

    #[test]
    fn parses_multi_property_mqtt_climate_without_primary_state() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/climate/heating/main/config",
                br#"{"name":"Heating","unique_id":"heating","current_temperature_topic":"heat/current","temperature_state_topic":"heat/target","temperature_command_topic":"heat/target/set","mode_state_topic":"heat/mode","mode_command_topic":"heat/mode/set","modes":["off","heat","auto"]}"#,
            );

        assert_eq!(entities.len(), 3);
        assert!(
            entities
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::Temperature))
        );
        let target = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::TargetTemperature))
            .expect("target temperature entity");
        assert!(
            target
                .observation(b"21.5")
                .is_some_and(|value| value.writable)
        );
        let mode = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::HvacMode))
            .expect("HVAC mode entity");
        assert_eq!(mode.options, vec!["off", "heat", "auto"]);
        assert_eq!(
            mode.command_payload(&CapabilityValue::Text("heat".into())),
            Some(b"heat".to_vec())
        );
    }

    #[test]
    fn parses_advanced_mqtt_climate_properties() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/climate/office/main/config",
                br#"{"name":"Office HVAC","unique_id":"office_hvac","action_topic":"hvac/action","fan_mode_state_topic":"hvac/fan","fan_mode_command_topic":"hvac/fan/set","fan_modes":["auto","low","high"],"preset_mode_state_topic":"hvac/preset","preset_mode_command_topic":"hvac/preset/set","preset_modes":["eco","comfort"]}"#,
            );

        assert_eq!(entities.len(), 3);
        assert!(
            entities
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::HvacAction))
        );
        let fan_mode = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::FanPresetMode))
            .expect("fan mode");
        assert_eq!(fan_mode.options, vec!["auto", "low", "high"]);
        let preset = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::ClimatePreset))
            .expect("climate preset");
        assert_eq!(preset.options, vec!["eco", "comfort"]);
    }

    #[test]
    fn parses_multi_property_mqtt_cover_fan_and_humidifier() {
        let cover = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/cover/blind/main/config",
                br#"{"name":"Blind","unique_id":"blind","state_topic":"blind/state","position_topic":"blind/position","set_position_topic":"blind/position/set","tilt_status_topic":"blind/tilt","tilt_command_topic":"blind/tilt/set"}"#,
            );
        assert_eq!(cover.len(), 3);
        assert!(
            cover
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::CoverPosition))
        );
        assert!(
            cover
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::CoverTilt))
        );

        let fan = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/fan/bedroom/main/config",
                br#"{"name":"Bedroom fan","unique_id":"bedroom_fan","state_topic":"fan/state","command_topic":"fan/set","percentage_state_topic":"fan/speed","percentage_command_topic":"fan/speed/set","oscillation_state_topic":"fan/oscillating","oscillation_command_topic":"fan/oscillating/set"}"#,
            );
        assert_eq!(fan.len(), 3);
        let oscillating = fan
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::FanOscillating))
            .expect("oscillation entity");
        assert_eq!(
            oscillating.observation(b"ON").map(|value| value.value),
            Some(CapabilityValue::Boolean(true))
        );

        let humidifier = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/humidifier/nursery/main/config",
                br#"{"name":"Nursery humidifier","unique_id":"nursery_humidifier","state_topic":"humidifier/state","command_topic":"humidifier/set","current_humidity_topic":"humidifier/current","target_humidity_state_topic":"humidifier/target","target_humidity_command_topic":"humidifier/target/set","mode_state_topic":"humidifier/mode","mode_command_topic":"humidifier/mode/set","modes":["auto","sleep"]}"#,
            );
        assert_eq!(humidifier.len(), 4);
        assert!(
            humidifier
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::TargetHumidity))
        );
        assert!(
            humidifier
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::HumidifierMode))
        );
    }

    #[test]
    fn parses_multi_property_mqtt_water_heater() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/water_heater/boiler/main/config",
                br#"{"name":"Boiler","unique_id":"boiler","current_temperature_topic":"boiler/current","temperature_state_topic":"boiler/target","temperature_command_topic":"boiler/target/set","mode_state_topic":"boiler/mode","mode_command_topic":"boiler/mode/set","modes":["off","eco","heat_pump"]}"#,
            );

        assert_eq!(entities.len(), 3);
        assert!(
            entities
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::Temperature))
        );
        assert!(
            entities
                .iter()
                .any(|entity| matches!(entity.kind, CapabilityKind::TargetTemperature))
        );
        let mode = entities
            .iter()
            .find(|entity| matches!(entity.kind, CapabilityKind::WaterHeaterMode))
            .expect("water heater mode");
        assert_eq!(mode.options, vec!["off", "eco", "heat_pump"]);
    }

    #[test]
    fn mqtt_lock_uses_home_assistant_default_command_payloads() {
        let lock = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/lock/front_door/config",
                br#"{"name":"Front door","unique_id":"front_door","state_topic":"door/state","command_topic":"door/set"}"#,
            )
            .expect("lock entity");

        assert_eq!(
            lock.command_payload(&CapabilityValue::Boolean(true)),
            Some(b"LOCK".to_vec())
        );
        assert_eq!(
            lock.command_payload(&CapabilityValue::Boolean(false)),
            Some(b"UNLOCK".to_vec())
        );
    }

    #[test]
    fn parses_command_only_mqtt_button() {
        let button = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/button/doorbell/chime/config",
                br#"{"name":"Test chime","unique_id":"test_chime","command_topic":"doorbell/chime","payload_press":"RING"}"#,
            )
            .expect("command-only button");

        assert!(button.state_topic.is_none());
        assert_eq!(button.command_topic.as_deref(), Some("doorbell/chime"));
        assert!(matches!(button.kind, CapabilityKind::ButtonEvent));
        assert_eq!(
            button.command_payload(&CapabilityValue::Text("press".into())),
            Some(b"RING".to_vec())
        );
    }

    #[test]
    fn parses_mqtt_vacuum_state_commands_fan_speed_and_segments() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/vacuum/cleaner/main/config",
                br#"{"name":"Cleaner","unique_id":"cleaner","state_topic":"cleaner/state","command_topic":"cleaner/command","supported_features":["start","pause","stop","return_home","locate","clean_spot","fan_speed"],"payload_return_to_base":"dock_now","set_fan_speed_topic":"cleaner/fan","fan_speed_list":["quiet","balanced","max"],"clean_segments_command_topic":"cleaner/segments"}"#,
            );

        assert_eq!(entities.len(), 4);
        let state = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::VacuumState)
            .expect("vacuum state");
        assert_eq!(
            state
                .observation(br#"{"state":"cleaning","fan_speed":"balanced"}"#)
                .map(|observation| observation.value),
            Some(CapabilityValue::Text("cleaning".into()))
        );
        assert!(!state.writable());

        let command = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::VacuumCommand)
            .expect("vacuum command");
        assert!(command.options.contains(&"pause".into()));
        assert_eq!(
            command.command_payload(&CapabilityValue::Text("return_home".into())),
            Some(b"dock_now".to_vec())
        );

        let fan = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::VacuumFanSpeed)
            .expect("vacuum fan speed");
        assert_eq!(fan.command_topic.as_deref(), Some("cleaner/fan"));
        assert_eq!(
            fan.observation(br#"{"state":"cleaning","fan_speed":"balanced"}"#)
                .map(|observation| observation.value),
            Some(CapabilityValue::Text("balanced".into()))
        );

        let mut areas = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::VacuumAreas)
            .expect("clean segments")
            .clone();
        let segment_observation = areas
            .segment_observation(br#"{"state":"docked","segments":{"1":"Kitchen","3":"Lounge"}}"#)
            .expect("segment names");
        assert_eq!(
            segment_observation.options,
            vec!["Kitchen".to_string(), "Lounge".to_string()]
        );
        assert_eq!(
            areas.command_payload(&CapabilityValue::TextList(vec![
                "Kitchen".into(),
                "Lounge".into(),
            ])),
            Some(br#"["1","3"]"#.to_vec())
        );
    }

    #[test]
    fn parses_mqtt_lawn_mower_activity_and_per_action_topics() {
        let entities = mqtt_discovery_entities(
                "homeassistant",
                "homeassistant/lawn_mower/mower/main/config",
                br#"{"name":"Mower","unique_id":"mower","activity_state_topic":"mower/activity","start_mowing_command_topic":"mower/start","pause_command_topic":"mower/pause","dock_command_topic":"mower/dock"}"#,
            );

        assert_eq!(entities.len(), 2);
        let state = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::LawnMowerState)
            .expect("mower state");
        assert_eq!(
            state
                .observation(b"mowing")
                .map(|observation| observation.value),
            Some(CapabilityValue::Text("mowing".into()))
        );
        let command = entities
            .iter()
            .find(|entity| entity.kind == CapabilityKind::LawnMowerCommand)
            .expect("mower command");
        assert!(command.writable());
        assert_eq!(
            command.command_topic_for(&CapabilityValue::Text("dock".into())),
            Some("mower/dock")
        );
        assert_eq!(
            command.command_payload(&CapabilityValue::Text("start_mowing".into())),
            Some(b"start_mowing".to_vec())
        );
    }

    #[test]
    fn expands_mqtt_base_topics_and_decodes_availability() {
        let entity = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/switch/pump/config",
                br#"{"~":"garden/pump","name":"Pump","unique_id":"pump","state_topic":"~/state","command_topic":"~/set","availability_topic":"~/status","payload_available":"ready","payload_not_available":"lost"}"#,
            )
            .expect("base-topic discovery");

        assert_eq!(entity.state_topic.as_deref(), Some("garden/pump/state"));
        assert_eq!(entity.command_topic.as_deref(), Some("garden/pump/set"));
        assert_eq!(
            entity.availability_topic.as_deref(),
            Some("garden/pump/status")
        );
        assert_eq!(entity.availability(b"ready"), Some(true));
        assert_eq!(entity.availability(b"lost"), Some(false));
        assert_eq!(entity.availability(b"maybe"), None);
    }

    #[test]
    fn parses_mqtt_select_options() {
        let entity = mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/select/aircon_mode/config",
                br#"{"name":"Aircon mode","unique_id":"aircon_mode","state_topic":"flat/aircon/mode","command_topic":"flat/aircon/mode/set","options":["auto","cool","heat"]}"#,
            )
            .expect("valid select discovery");
        let observed = entity.observation(b"cool").expect("select observation");
        assert_eq!(observed.value, CapabilityValue::Text("cool".into()));
        assert_eq!(observed.options, vec!["auto", "cool", "heat"]);
    }

    #[test]
    fn rejects_unknown_or_malformed_mqtt_discovery() {
        assert!(mqtt_discovery_entity("homeassistant", "wrong/sensor/a/config", b"{}").is_none());
        assert!(
            mqtt_discovery_entity(
                "homeassistant",
                "homeassistant/unknown/a/config",
                br#"{"state_topic":"a"}"#
            )
            .is_none()
        );
    }

    #[test]
    fn validates_and_normalises_external_adapter_events() {
        let event: AdapterEvent = serde_json::from_value(serde_json::json!({
            "adapter": "modbus-local",
            "protocol": "modbus",
            "address": "10.0.0.42:1",
            "name": "Hot water cylinder",
            "observations": [{"kind": "temperature", "value": 54.2, "unit": "°C"},
                {"kind": "switch", "value": false, "writable": true}]
        }))
        .expect("typed adapter event");
        assert!(event.validate());
        let observations = event.into_observations();
        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].value, CapabilityValue::Number(54.2));
        assert!(observations[1].writable);
    }

    #[test]
    fn rejects_unsafe_external_adapter_events() {
        let event = AdapterEvent {
            adapter: "driver".into(),
            protocol: "custom".into(),
            address: "device".into(),
            name: "Sensor".into(),
            rssi: None,
            observations: vec![AdapterObservation {
                name: None,
                kind: CapabilityKind::Temperature,
                value: CapabilityValue::Number(f64::NAN),
                unit: Some("°C".into()),
                writable: false,
                options: vec![],
            }],
        };
        assert!(!event.validate());
    }

    #[test]
    fn decodes_bthome_temperature_humidity_and_motion() {
        let decoded = decode_bthome_v2(&[0x40, 0x02, 0xa1, 0x08, 0x03, 0x7c, 0x11, 0x21, 0x01]);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].value, CapabilityValue::Number(22.09));
        assert_eq!(decoded[1].value, CapabilityValue::Number(44.76));
        assert_eq!(decoded[2].value, CapabilityValue::Boolean(true));
    }

    #[test]
    fn rejects_encrypted_or_truncated_bthome_data() {
        assert!(decode_bthome_v2(&[0x41, 0x02, 0]).is_empty());
        assert!(decode_bthome_v2(&[0x40, 0x02, 0]).is_empty());
    }

    #[test]
    fn decodes_current_bthome_numeric_and_binary_table() {
        let decoded = decode_bthome_v2(&[
            0x40, 0x04, 0x13, 0x8a, 0x01, 0x0b, 0x02, 0x1b, 0x00, 0x13, 0x33, 0x01, 0x1a, 0x01,
            0x28, 0x00, 0x2d, 0x01,
        ]);
        assert_eq!(decoded.len(), 6);
        assert!(matches!(decoded[0].kind, CapabilityKind::Pressure));
        assert_eq!(decoded[1].value, CapabilityValue::Number(69.14));
        assert!(matches!(
            decoded[2].kind,
            CapabilityKind::VolatileOrganicCompounds
        ));
        assert!(matches!(decoded[3].kind, CapabilityKind::Door));
        assert_eq!(decoded[4].value, CapabilityValue::Boolean(true));
        assert!(matches!(decoded[5].kind, CapabilityKind::Window));
    }

    #[test]
    fn decodes_bthome_text_timestamp_and_button_event() {
        let decoded = decode_bthome_v2(&[
            0x40, 0x3a, 0x02, 0x50, 0x5d, 0x39, 0x61, 0x64, 0x53, 0x05, b'H', b'e', b'l', b'l',
            b'o',
        ]);
        assert_eq!(decoded.len(), 3);
        assert_eq!(
            decoded[0].value,
            CapabilityValue::Text("double_press".into())
        );
        assert!(matches!(decoded[1].kind, CapabilityKind::Timestamp));
        assert_eq!(decoded[2].value, CapabilityValue::Text("Hello".into()));
    }

    #[test]
    fn normalises_bthome_lock_to_true_when_locked() {
        let decoded = decode_bthome_v2(&[0x40, 0x1f, 0x00, 0x1f, 0x01]);
        assert_eq!(decoded[0].value, CapabilityValue::Boolean(true));
        assert_eq!(decoded[1].value, CapabilityValue::Boolean(false));
    }

    #[test]
    fn authenticates_official_encrypted_bthome_example() {
        let data = hex::decode("41e445f3c9962b332211006c7c4519").expect("valid fixture");
        let mac: [u8; 6] = hex::decode("5448e68f80a5")
            .expect("valid fixture")
            .try_into()
            .expect("six byte mac");
        let key: [u8; 16] = hex::decode("231d39c1d7cc1ab1aee224cd096db932")
            .expect("valid fixture")
            .try_into()
            .expect("sixteen byte key");
        let (counter, decoded) =
            decode_bthome_v2_encrypted(&data, &mac, &key).expect("authenticated payload");
        assert_eq!(counter, 0x0011_2233);
        assert_eq!(decoded.len(), 2);
        assert!(
            decoded[0]
                .value
                .number()
                .is_some_and(|value| (value - 25.06).abs() < 1e-9)
        );
        assert!(
            decoded[1]
                .value
                .number()
                .is_some_and(|value| (value - 50.55).abs() < 1e-9)
        );

        let mut tampered = data;
        tampered[2] ^= 1;
        assert!(decode_bthome_v2_encrypted(&tampered, &mac, &key).is_none());
    }

    #[test]
    fn normalises_zigbee2mqtt_sensor_and_binary_state() {
        let values = zigbee2mqtt_observations(&serde_json::json!({
            "temperature": 21.7,
            "humidity": 48.0,
            "occupancy": true,
            "state": "ON",
            "unknown_vendor_value": 42
        }));
        assert_eq!(values.len(), 4);
        assert!(matches!(
            values[0].kind,
            CapabilityKind::Humidity
                | CapabilityKind::Occupancy
                | CapabilityKind::Switch
                | CapabilityKind::Temperature
        ));
        assert!(
            values
                .iter()
                .any(|value| value.value == CapabilityValue::Boolean(true))
        );
    }

    #[test]
    fn normalises_zigbee2mqtt_cover_climate_lock_and_events() {
        let values = zigbee2mqtt_observations(&serde_json::json!({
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
                .any(|value| { value.kind == CapabilityKind::CoverPosition && value.writable })
        );
        assert!(
            values
                .iter()
                .any(|value| { value.kind == CapabilityKind::TargetTemperature && value.writable })
        );
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::Lock && value.value == CapabilityValue::Boolean(true)
        }));
        assert!(
            values
                .iter()
                .any(|value| { value.kind == CapabilityKind::ButtonEvent && !value.writable })
        );
    }

    #[test]
    fn normalises_zigbee2mqtt_fan_humidity_and_valve_controls() {
        let values = zigbee2mqtt_observations(&serde_json::json!({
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
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::FanOscillating
                && value.value == CapabilityValue::Boolean(true)
        }));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::TargetHumidity)
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::ValvePosition)
        );
    }
}
