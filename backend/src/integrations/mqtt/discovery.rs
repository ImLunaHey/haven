use super::{MqttDiscoveryEntity, mqtt_component_kind, mqtt_value_field};
use crate::domain::CapabilityKind;
use serde::Deserialize;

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
