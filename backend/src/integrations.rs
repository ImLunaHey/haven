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

#[derive(Debug, Clone, Deserialize)]
struct MqttDiscoveryPayload {
    #[serde(rename = "~")]
    base_topic: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(alias = "uniq_id")]
    unique_id: Option<String>,
    #[serde(alias = "stat_t")]
    state_topic: Option<String>,
    #[serde(alias = "cmd_t")]
    command_topic: Option<String>,
    #[serde(alias = "act_stat_t")]
    activity_state_topic: Option<String>,
    #[serde(alias = "act_val_tpl")]
    activity_value_template: Option<String>,
    #[serde(alias = "dev_cla")]
    device_class: Option<String>,
    #[serde(alias = "unit_of_meas")]
    unit_of_measurement: Option<String>,
    #[serde(alias = "val_tpl")]
    value_template: Option<String>,
    #[serde(alias = "pl_on")]
    payload_on: Option<String>,
    #[serde(alias = "pl_off")]
    payload_off: Option<String>,
    #[serde(alias = "pl_prs")]
    payload_press: Option<String>,
    #[serde(alias = "avty_t")]
    availability_topic: Option<String>,
    #[serde(default = "mqtt_available", alias = "pl_avail")]
    payload_available: String,
    #[serde(default = "mqtt_not_available", alias = "pl_not_avail")]
    payload_not_available: String,
    #[serde(default)]
    options: Vec<String>,
    #[serde(alias = "bri_stat_t")]
    brightness_state_topic: Option<String>,
    #[serde(alias = "bri_cmd_t")]
    brightness_command_topic: Option<String>,
    #[serde(alias = "bri_val_tpl")]
    brightness_value_template: Option<String>,
    #[serde(alias = "bri_scl")]
    brightness_scale: Option<f64>,
    #[serde(alias = "pos_t")]
    position_topic: Option<String>,
    #[serde(alias = "set_pos_t")]
    set_position_topic: Option<String>,
    #[serde(alias = "tilt_status_t")]
    tilt_status_topic: Option<String>,
    #[serde(alias = "tilt_cmd_t")]
    tilt_command_topic: Option<String>,
    #[serde(alias = "curr_temp_t")]
    current_temperature_topic: Option<String>,
    #[serde(alias = "curr_temp_tpl")]
    current_temperature_template: Option<String>,
    #[serde(alias = "temp_stat_t")]
    temperature_state_topic: Option<String>,
    #[serde(alias = "temp_cmd_t")]
    temperature_command_topic: Option<String>,
    #[serde(alias = "temp_stat_tpl")]
    temperature_state_template: Option<String>,
    #[serde(alias = "mode_stat_t")]
    mode_state_topic: Option<String>,
    #[serde(alias = "mode_cmd_t")]
    mode_command_topic: Option<String>,
    #[serde(alias = "mode_stat_tpl")]
    mode_state_template: Option<String>,
    #[serde(default)]
    modes: Vec<String>,
    #[serde(alias = "act_t")]
    action_topic: Option<String>,
    #[serde(alias = "act_tpl")]
    action_template: Option<String>,
    #[serde(alias = "fan_mode_stat_t")]
    fan_mode_state_topic: Option<String>,
    #[serde(alias = "fan_mode_cmd_t")]
    fan_mode_command_topic: Option<String>,
    #[serde(alias = "fan_mode_stat_tpl")]
    fan_mode_state_template: Option<String>,
    #[serde(default)]
    fan_modes: Vec<String>,
    #[serde(alias = "pr_mode_stat_t")]
    preset_mode_state_topic: Option<String>,
    #[serde(alias = "pr_mode_cmd_t")]
    preset_mode_command_topic: Option<String>,
    #[serde(alias = "pr_mode_val_tpl")]
    preset_mode_value_template: Option<String>,
    #[serde(default)]
    preset_modes: Vec<String>,
    #[serde(alias = "pct_stat_t")]
    percentage_state_topic: Option<String>,
    #[serde(alias = "pct_cmd_t")]
    percentage_command_topic: Option<String>,
    #[serde(alias = "osc_stat_t")]
    oscillation_state_topic: Option<String>,
    #[serde(alias = "osc_cmd_t")]
    oscillation_command_topic: Option<String>,
    #[serde(alias = "curr_hum_t")]
    current_humidity_topic: Option<String>,
    #[serde(alias = "target_hum_stat_t")]
    target_humidity_state_topic: Option<String>,
    #[serde(alias = "target_hum_cmd_t")]
    target_humidity_command_topic: Option<String>,
    #[serde(default)]
    supported_features: Vec<String>,
    #[serde(default)]
    fan_speed_list: Vec<String>,
    set_fan_speed_topic: Option<String>,
    clean_segments_command_topic: Option<String>,
    payload_start: Option<String>,
    payload_pause: Option<String>,
    payload_stop: Option<String>,
    payload_return_to_base: Option<String>,
    payload_clean_spot: Option<String>,
    payload_locate: Option<String>,
    dock_command_topic: Option<String>,
    pause_command_topic: Option<String>,
    start_mowing_command_topic: Option<String>,
}

fn mqtt_available() -> String {
    "online".into()
}

fn mqtt_not_available() -> String {
    "offline".into()
}

/// Parses a standard Home Assistant MQTT discovery config topic and payload.
pub fn mqtt_discovery_entity(
    discovery_prefix: &str,
    topic: &str,
    payload: &[u8],
) -> Option<MqttDiscoveryEntity> {
    mqtt_discovery_entities(discovery_prefix, topic, payload)
        .into_iter()
        .next()
}

pub fn mqtt_discovery_entities(
    discovery_prefix: &str,
    topic: &str,
    payload: &[u8],
) -> Vec<MqttDiscoveryEntity> {
    let prefix = format!("{}/", discovery_prefix.trim_end_matches('/'));
    let Some(relative) = topic.strip_prefix(&prefix) else {
        return vec![];
    };
    let mut parts = relative.split('/');
    let Some(component) = parts.next() else {
        return vec![];
    };
    let path = parts.collect::<Vec<_>>();
    if path.last().copied() != Some("config") || path.len() < 2 || payload.is_empty() {
        return vec![];
    }
    let Some(object_id) = path
        .get(path.len().saturating_sub(2))
        .map(|value| value.to_string())
    else {
        return vec![];
    };
    let Ok(config) = serde_json::from_slice::<MqttDiscoveryPayload>(payload) else {
        return vec![];
    };
    let Some(kind) = mqtt_component_kind(component, config.device_class.as_deref()) else {
        return vec![];
    };
    let unique_id = config
        .unique_id
        .clone()
        .unwrap_or_else(|| format!("{component}:{object_id}"));
    let name = if config.name.trim().is_empty() {
        object_id.replace('_', " ")
    } else {
        config.name.trim().to_string()
    };
    let address = format!("mqtt:{unique_id}");
    let default_on = if component == "lock" { "LOCK" } else { "ON" };
    let default_off = if component == "lock" { "UNLOCK" } else { "OFF" };
    let resolve_topic = |topic: Option<String>| {
        topic.map(|topic| {
            config
                .base_topic
                .as_deref()
                .map_or(topic.clone(), |base| topic.replace('~', base))
        })
    };
    let make = |kind: CapabilityKind,
                state_topic: Option<String>,
                command_topic: Option<String>,
                unit: Option<String>,
                options: Vec<String>,
                template: Option<String>,
                multiplier: f64| {
        let state_topic = resolve_topic(state_topic)?.trim().to_string();
        (!state_topic.is_empty()).then_some(MqttDiscoveryEntity {
            address: address.clone(),
            name: name.clone(),
            state_topic: Some(state_topic),
            metadata_topic: None,
            command_topic: resolve_topic(command_topic).filter(|topic| !topic.trim().is_empty()),
            availability_topic: resolve_topic(config.availability_topic.clone())
                .filter(|topic| !topic.trim().is_empty()),
            kind,
            unit,
            options,
            value_field: template.as_deref().and_then(mqtt_value_field),
            payload_on: config
                .payload_on
                .clone()
                .unwrap_or_else(|| default_on.into()),
            payload_off: config
                .payload_off
                .clone()
                .unwrap_or_else(|| default_off.into()),
            numeric_multiplier: multiplier,
            command_payload: None,
            command_topics: std::collections::HashMap::new(),
            command_payloads: std::collections::HashMap::new(),
            segment_ids: std::collections::HashMap::new(),
            payload_available: config.payload_available.clone(),
            payload_not_available: config.payload_not_available.clone(),
        })
    };
    let mut entities = vec![];
    let primary_state_topic = if component == "lawn_mower" {
        config.activity_state_topic.clone()
    } else {
        config.state_topic.clone()
    };
    let primary_command_topic = if matches!(component, "vacuum" | "lawn_mower") {
        None
    } else {
        config.command_topic.clone()
    };
    let primary_template = if component == "vacuum" && config.value_template.is_none() {
        Some("{{ value_json.state }}".into())
    } else if component == "lawn_mower" {
        config.activity_value_template.clone()
    } else {
        config.value_template.clone()
    };
    if let Some(entity) = make(
        kind,
        primary_state_topic,
        primary_command_topic,
        config.unit_of_measurement.clone(),
        config.options.clone(),
        primary_template,
        1.0,
    ) {
        entities.push(entity);
    }
    if component == "light" {
        let scale = config.brightness_scale.unwrap_or(255.0);
        if scale.is_finite()
            && scale > 0.0
            && let Some(entity) = make(
                CapabilityKind::Brightness,
                config.brightness_state_topic.clone(),
                config.brightness_command_topic.clone(),
                Some("%".into()),
                vec![],
                config.brightness_value_template.clone(),
                100.0 / scale,
            )
        {
            entities.push(entity);
        }
    }
    if component == "cover" {
        if let Some(entity) = make(
            CapabilityKind::CoverPosition,
            config.position_topic.clone(),
            config.set_position_topic.clone(),
            Some("%".into()),
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::CoverTilt,
            config.tilt_status_topic.clone(),
            config.tilt_command_topic.clone(),
            Some("%".into()),
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
    }
    if component == "climate" {
        if let Some(entity) = make(
            CapabilityKind::Temperature,
            config.current_temperature_topic.clone(),
            None,
            config
                .unit_of_measurement
                .clone()
                .or_else(|| Some("°C".into())),
            vec![],
            config.current_temperature_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::TargetTemperature,
            config.temperature_state_topic.clone(),
            config.temperature_command_topic.clone(),
            config
                .unit_of_measurement
                .clone()
                .or_else(|| Some("°C".into())),
            vec![],
            config.temperature_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::HvacMode,
            config.mode_state_topic.clone(),
            config.mode_command_topic.clone(),
            None,
            config.modes.clone(),
            config.mode_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::HvacAction,
            config.action_topic.clone(),
            None,
            None,
            vec![],
            config.action_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::FanPresetMode,
            config.fan_mode_state_topic.clone(),
            config.fan_mode_command_topic.clone(),
            None,
            config.fan_modes.clone(),
            config.fan_mode_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::ClimatePreset,
            config.preset_mode_state_topic.clone(),
            config.preset_mode_command_topic.clone(),
            None,
            config.preset_modes.clone(),
            config.preset_mode_value_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
    }
    if component == "fan" {
        if let Some(entity) = make(
            CapabilityKind::FanPercentage,
            config.percentage_state_topic.clone(),
            config.percentage_command_topic.clone(),
            Some("%".into()),
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::FanOscillating,
            config.oscillation_state_topic.clone(),
            config.oscillation_command_topic.clone(),
            None,
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
    }
    if component == "humidifier" {
        if let Some(entity) = make(
            CapabilityKind::Humidity,
            config.current_humidity_topic.clone(),
            None,
            Some("%".into()),
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::TargetHumidity,
            config.target_humidity_state_topic.clone(),
            config.target_humidity_command_topic.clone(),
            Some("%".into()),
            vec![],
            None,
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::HumidifierMode,
            config.mode_state_topic.clone(),
            config.mode_command_topic.clone(),
            None,
            config.modes.clone(),
            config.mode_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
    }
    if component == "water_heater" {
        if let Some(entity) = make(
            CapabilityKind::Temperature,
            config.current_temperature_topic.clone(),
            None,
            config
                .unit_of_measurement
                .clone()
                .or_else(|| Some("°C".into())),
            vec![],
            config.current_temperature_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::TargetTemperature,
            config.temperature_state_topic.clone(),
            config.temperature_command_topic.clone(),
            config
                .unit_of_measurement
                .clone()
                .or_else(|| Some("°C".into())),
            vec![],
            config.temperature_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
        if let Some(entity) = make(
            CapabilityKind::WaterHeaterMode,
            config.mode_state_topic.clone(),
            config.mode_command_topic.clone(),
            None,
            config.modes.clone(),
            config.mode_state_template.clone(),
            1.0,
        ) {
            entities.push(entity);
        }
    }
    if component == "vacuum" {
        let features = if config.supported_features.is_empty() {
            vec!["start", "stop", "return_home", "clean_spot"]
        } else {
            config
                .supported_features
                .iter()
                .map(String::as_str)
                .collect()
        };
        let options = features
            .into_iter()
            .filter(|feature| {
                matches!(
                    *feature,
                    "start" | "pause" | "stop" | "return_home" | "clean_spot" | "locate"
                )
            })
            .map(str::to_string)
            .collect::<Vec<_>>();
        if let Some(command_topic) =
            resolve_topic(config.command_topic.clone()).filter(|topic| !topic.trim().is_empty())
            && !options.is_empty()
        {
            let command_payloads = [
                ("start", config.payload_start.as_deref().unwrap_or("start")),
                ("pause", config.payload_pause.as_deref().unwrap_or("pause")),
                ("stop", config.payload_stop.as_deref().unwrap_or("stop")),
                (
                    "return_home",
                    config
                        .payload_return_to_base
                        .as_deref()
                        .unwrap_or("return_to_base"),
                ),
                (
                    "clean_spot",
                    config.payload_clean_spot.as_deref().unwrap_or("clean_spot"),
                ),
                (
                    "locate",
                    config.payload_locate.as_deref().unwrap_or("locate"),
                ),
            ]
            .into_iter()
            .map(|(command, payload)| (command.to_string(), payload.to_string()))
            .collect();
            entities.push(MqttDiscoveryEntity {
                address: address.clone(),
                name: name.clone(),
                state_topic: None,
                metadata_topic: None,
                command_topic: Some(command_topic),
                availability_topic: resolve_topic(config.availability_topic.clone())
                    .filter(|topic| !topic.trim().is_empty()),
                kind: CapabilityKind::VacuumCommand,
                unit: None,
                options,
                value_field: None,
                payload_on: default_on.into(),
                payload_off: default_off.into(),
                numeric_multiplier: 1.0,
                command_payload: None,
                command_topics: std::collections::HashMap::new(),
                command_payloads,
                segment_ids: std::collections::HashMap::new(),
                payload_available: config.payload_available.clone(),
                payload_not_available: config.payload_not_available.clone(),
            });
        }
        if let Some(command_topic) = resolve_topic(config.set_fan_speed_topic.clone())
            .filter(|topic| !topic.trim().is_empty())
            && !config.fan_speed_list.is_empty()
        {
            entities.push(MqttDiscoveryEntity {
                address: address.clone(),
                name: name.clone(),
                state_topic: resolve_topic(config.state_topic.clone()),
                metadata_topic: None,
                command_topic: Some(command_topic),
                availability_topic: resolve_topic(config.availability_topic.clone())
                    .filter(|topic| !topic.trim().is_empty()),
                kind: CapabilityKind::VacuumFanSpeed,
                unit: None,
                options: config.fan_speed_list.clone(),
                value_field: Some("fan_speed".into()),
                payload_on: default_on.into(),
                payload_off: default_off.into(),
                numeric_multiplier: 1.0,
                command_payload: None,
                command_topics: std::collections::HashMap::new(),
                command_payloads: std::collections::HashMap::new(),
                segment_ids: std::collections::HashMap::new(),
                payload_available: config.payload_available.clone(),
                payload_not_available: config.payload_not_available.clone(),
            });
        }
        if let Some(command_topic) = resolve_topic(config.clean_segments_command_topic.clone())
            .filter(|topic| !topic.trim().is_empty())
        {
            entities.push(MqttDiscoveryEntity {
                address: address.clone(),
                name: name.clone(),
                state_topic: None,
                metadata_topic: resolve_topic(config.state_topic.clone()),
                command_topic: Some(command_topic),
                availability_topic: resolve_topic(config.availability_topic.clone())
                    .filter(|topic| !topic.trim().is_empty()),
                kind: CapabilityKind::VacuumAreas,
                unit: None,
                options: vec![],
                value_field: None,
                payload_on: default_on.into(),
                payload_off: default_off.into(),
                numeric_multiplier: 1.0,
                command_payload: None,
                command_topics: std::collections::HashMap::new(),
                command_payloads: std::collections::HashMap::new(),
                segment_ids: std::collections::HashMap::new(),
                payload_available: config.payload_available.clone(),
                payload_not_available: config.payload_not_available.clone(),
            });
        }
    }
    if component == "lawn_mower" {
        let common_topic = resolve_topic(config.command_topic.clone());
        let command_topics = [
            (
                "start_mowing",
                resolve_topic(config.start_mowing_command_topic.clone())
                    .or_else(|| common_topic.clone()),
            ),
            (
                "pause",
                resolve_topic(config.pause_command_topic.clone()).or_else(|| common_topic.clone()),
            ),
            (
                "dock",
                resolve_topic(config.dock_command_topic.clone()).or_else(|| common_topic.clone()),
            ),
        ]
        .into_iter()
        .filter_map(|(command, topic)| {
            topic
                .filter(|topic| !topic.trim().is_empty())
                .map(|topic| (command.to_string(), topic))
        })
        .collect::<std::collections::HashMap<_, _>>();
        if !command_topics.is_empty() {
            let options = command_topics.keys().cloned().collect();
            entities.push(MqttDiscoveryEntity {
                address: address.clone(),
                name: name.clone(),
                state_topic: None,
                metadata_topic: None,
                command_topic: common_topic,
                availability_topic: resolve_topic(config.availability_topic.clone())
                    .filter(|topic| !topic.trim().is_empty()),
                kind: CapabilityKind::LawnMowerCommand,
                unit: None,
                options,
                value_field: None,
                payload_on: default_on.into(),
                payload_off: default_off.into(),
                numeric_multiplier: 1.0,
                command_payload: None,
                command_topics,
                command_payloads: std::collections::HashMap::new(),
                segment_ids: std::collections::HashMap::new(),
                payload_available: config.payload_available.clone(),
                payload_not_available: config.payload_not_available.clone(),
            });
        }
    }
    if component == "button"
        && entities.is_empty()
        && let Some(command_topic) =
            resolve_topic(config.command_topic.clone()).filter(|topic| !topic.trim().is_empty())
    {
        entities.push(MqttDiscoveryEntity {
            address,
            name,
            state_topic: None,
            metadata_topic: None,
            command_topic: Some(command_topic),
            availability_topic: resolve_topic(config.availability_topic.clone())
                .filter(|topic| !topic.trim().is_empty()),
            kind: CapabilityKind::ButtonEvent,
            unit: None,
            options: vec![],
            value_field: None,
            payload_on: default_on.into(),
            payload_off: default_off.into(),
            numeric_multiplier: 1.0,
            command_payload: Some(
                config
                    .payload_press
                    .clone()
                    .unwrap_or_else(|| "PRESS".into()),
            ),
            command_topics: std::collections::HashMap::new(),
            command_payloads: std::collections::HashMap::new(),
            segment_ids: std::collections::HashMap::new(),
            payload_available: config.payload_available.clone(),
            payload_not_available: config.payload_not_available.clone(),
        });
    }
    entities
}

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
