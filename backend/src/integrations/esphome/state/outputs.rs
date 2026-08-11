use super::{EntityKey, EntityState, helpers, mapped};
use crate::{
    domain::CapabilityKind,
    integrations::{
        ObservedCapability,
        esphome::{Entity, EntityKind},
    },
};
use esphome_native_api::parser::ProtoMessage;
use std::collections::HashMap;

pub(super) fn decode(
    message: &ProtoMessage,
    entities: &HashMap<EntityKey, Entity>,
) -> Option<EntityState> {
    match message {
        ProtoMessage::LightStateResponse(value) => mapped(
            entities,
            EntityKind::Light,
            value.device_id,
            value.key,
            value,
            light,
        ),
        ProtoMessage::FanStateResponse(value) => mapped(
            entities,
            EntityKind::Fan,
            value.device_id,
            value.key,
            value,
            fan,
        ),
        ProtoMessage::CoverStateResponse(value) => mapped(
            entities,
            EntityKind::Cover,
            value.device_id,
            value.key,
            value,
            |_entity, value| cover(value),
        ),
        ProtoMessage::ClimateStateResponse(value) => mapped(
            entities,
            EntityKind::Climate,
            value.device_id,
            value.key,
            value,
            climate,
        ),
        _ => None,
    }
}

fn light(
    entity: &Entity,
    value: &esphome_native_api::proto::LightStateResponse,
) -> Vec<ObservedCapability> {
    let mut output = vec![helpers::boolean(CapabilityKind::Switch, value.state, true)];
    if entity.features & 2 != 0 {
        output.push(helpers::number(
            CapabilityKind::Brightness,
            f64::from(value.brightness) * 100.0,
            Some("%"),
            true,
        ));
    }
    if entity.features & 8 != 0 {
        output.push(helpers::number(
            CapabilityKind::ColorTemperature,
            f64::from(value.color_temperature),
            Some("mired"),
            true,
        ));
    }
    if entity.features & 32 != 0 {
        let (hue, saturation) = helpers::rgb_to_hsv(value.red, value.green, value.blue);
        output.push(helpers::number(
            CapabilityKind::ColorHue,
            hue,
            Some("°"),
            true,
        ));
        output.push(helpers::number(
            CapabilityKind::ColorSaturation,
            saturation,
            Some("%"),
            true,
        ));
    }
    if !entity.options.is_empty() {
        output.push(helpers::text(
            CapabilityKind::Effect,
            value.effect.clone(),
            true,
            entity.options.clone(),
        ));
    }
    output
}

fn fan(
    entity: &Entity,
    value: &esphome_native_api::proto::FanStateResponse,
) -> Vec<ObservedCapability> {
    let mut output = vec![helpers::boolean(CapabilityKind::Switch, value.state, true)];
    let speed_count = entity.features >> 8;
    if entity.features & 1 != 0 && speed_count > 0 {
        output.push(helpers::number(
            CapabilityKind::FanPercentage,
            f64::from(value.speed_level) * 100.0 / f64::from(speed_count),
            Some("%"),
            true,
        ));
    }
    if entity.features & 2 != 0 {
        output.push(helpers::boolean(
            CapabilityKind::FanOscillating,
            value.oscillating,
            true,
        ));
    }
    if entity.features & 4 != 0 {
        output.push(helpers::text(
            CapabilityKind::FanDirection,
            if value.direction == 1 {
                "reverse"
            } else {
                "forward"
            }
            .into(),
            true,
            vec!["forward".into(), "reverse".into()],
        ));
    }
    if !entity.options.is_empty() {
        output.push(helpers::text(
            CapabilityKind::FanPresetMode,
            value.preset_mode.clone(),
            true,
            entity.options.clone(),
        ));
    }
    output
}

#[allow(deprecated)]
fn cover(value: &esphome_native_api::proto::CoverStateResponse) -> Vec<ObservedCapability> {
    vec![
        helpers::number(
            CapabilityKind::CoverPosition,
            f64::from(value.position) * 100.0,
            Some("%"),
            true,
        ),
        helpers::number(
            CapabilityKind::CoverTilt,
            f64::from(value.tilt) * 100.0,
            Some("%"),
            true,
        ),
        helpers::text(
            CapabilityKind::CoverState,
            match value.current_operation {
                1 => "opening",
                2 => "closing",
                _ => {
                    if value.position <= 0.01 {
                        "closed"
                    } else {
                        "open"
                    }
                }
            }
            .into(),
            false,
            Vec::new(),
        ),
    ]
}

fn climate(
    entity: &Entity,
    value: &esphome_native_api::proto::ClimateStateResponse,
) -> Vec<ObservedCapability> {
    let mut output = Vec::new();
    if entity.features & 1 != 0 {
        output.push(helpers::number(
            CapabilityKind::Temperature,
            f64::from(value.current_temperature),
            Some("°C"),
            false,
        ));
    }
    if entity.features & 2 != 0 {
        output.push(helpers::number(
            CapabilityKind::TargetTemperatureLow,
            f64::from(value.target_temperature_low),
            Some("°C"),
            true,
        ));
        output.push(helpers::number(
            CapabilityKind::TargetTemperatureHigh,
            f64::from(value.target_temperature_high),
            Some("°C"),
            true,
        ));
    } else {
        output.push(helpers::number(
            CapabilityKind::TargetTemperature,
            f64::from(value.target_temperature),
            Some("°C"),
            true,
        ));
    }
    if entity.features & 8 != 0 {
        output.push(helpers::number(
            CapabilityKind::Humidity,
            f64::from(value.current_humidity),
            Some("%"),
            false,
        ));
    }
    if entity.features & 16 != 0 {
        output.push(helpers::number(
            CapabilityKind::TargetHumidity,
            f64::from(value.target_humidity),
            Some("%"),
            true,
        ));
    }
    output.push(helpers::text(
        CapabilityKind::HvacMode,
        climate_mode(value.mode).into(),
        true,
        vec![
            "off".into(),
            "heat_cool".into(),
            "cool".into(),
            "heat".into(),
            "fan_only".into(),
            "dry".into(),
            "auto".into(),
        ],
    ));
    if entity.features & 4 != 0 {
        output.push(helpers::text(
            CapabilityKind::HvacAction,
            climate_action(value.action).into(),
            false,
            Vec::new(),
        ));
    }
    output
}

fn climate_mode(value: i32) -> &'static str {
    match value {
        1 => "heat_cool",
        2 => "cool",
        3 => "heat",
        4 => "fan_only",
        5 => "dry",
        6 => "auto",
        _ => "off",
    }
}
fn climate_action(value: i32) -> &'static str {
    match value {
        1 => "cooling",
        2 => "heating",
        3 => "idle",
        4 => "drying",
        5 => "fan",
        _ => "off",
    }
}
