use super::{Entity, EntityKind};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::Result;
use esphome_native_api::{parser::ProtoMessage, proto::*};

mod helpers;
mod temporal;
use helpers::{boolean, context_number, hsv_to_rgb, number_value, percent, text};

pub(super) fn encode(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
    context: &[ObservedCapability],
) -> Result<ProtoMessage> {
    match entity.kind {
        EntityKind::Switch => switch(entity, capability, value),
        EntityKind::Light => light(entity, capability, value, context),
        EntityKind::Cover => cover(entity, capability, value),
        EntityKind::Fan => fan(entity, capability, value),
        EntityKind::Climate => climate(entity, capability, value),
        EntityKind::Number => number(entity, value),
        EntityKind::Select => select(entity, value),
        EntityKind::Lock => lock(entity, value),
        EntityKind::Button => button(entity, value),
        EntityKind::MediaPlayer => media(entity, capability, value),
        EntityKind::Alarm => alarm(entity, value),
        EntityKind::Text => text_command(entity, value),
        EntityKind::Date => temporal::date(entity, value),
        EntityKind::Time => temporal::time(entity, value),
        EntityKind::Valve => valve(entity, value),
        EntityKind::DateTime => temporal::datetime(entity, value),
        EntityKind::Update => update(entity, value),
        _ => anyhow::bail!("ESPHome entity is read-only"),
    }
}

fn switch(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<ProtoMessage> {
    anyhow::ensure!(
        *capability == CapabilityKind::Switch,
        "unsupported ESPHome switch capability"
    );
    Ok(ProtoMessage::SwitchCommandRequest(SwitchCommandRequest {
        key: entity.key,
        state: boolean(value)?,
        device_id: entity.device_id,
    }))
}

fn light(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
    context: &[ObservedCapability],
) -> Result<ProtoMessage> {
    let mut request = LightCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
        ..Default::default()
    };
    match capability {
        CapabilityKind::Switch => {
            request.has_state = true;
            request.state = boolean(value)?;
        }
        CapabilityKind::Brightness => {
            request.has_brightness = true;
            request.brightness = percent(value)?;
        }
        CapabilityKind::ColorTemperature => {
            request.has_color_temperature = true;
            request.color_temperature = number_value(value)? as f32;
        }
        CapabilityKind::Effect => {
            request.has_effect = true;
            request.effect = text(value)?.into();
        }
        CapabilityKind::ColorHue | CapabilityKind::ColorSaturation => {
            let hue = if *capability == CapabilityKind::ColorHue {
                number_value(value)?
            } else {
                context_number(context, CapabilityKind::ColorHue).unwrap_or(0.0)
            };
            let saturation = if *capability == CapabilityKind::ColorSaturation {
                number_value(value)?
            } else {
                context_number(context, CapabilityKind::ColorSaturation).unwrap_or(100.0)
            };
            let brightness = context_number(context, CapabilityKind::Brightness).unwrap_or(100.0);
            let (red, green, blue) = hsv_to_rgb(hue, saturation / 100.0, brightness / 100.0);
            request.has_rgb = true;
            request.red = red;
            request.green = green;
            request.blue = blue;
        }
        _ => anyhow::bail!("unsupported ESPHome light capability"),
    }
    Ok(ProtoMessage::LightCommandRequest(request))
}

#[allow(deprecated)]
fn cover(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<ProtoMessage> {
    let mut request = CoverCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
        ..Default::default()
    };
    match capability {
        CapabilityKind::CoverPosition => {
            request.has_position = true;
            request.position = percent(value)?;
        }
        CapabilityKind::CoverTilt => {
            request.has_tilt = true;
            request.tilt = percent(value)?;
        }
        CapabilityKind::CoverState if text(value)? == "stop" => request.stop = true,
        _ => anyhow::bail!("unsupported ESPHome cover capability"),
    }
    Ok(ProtoMessage::CoverCommandRequest(request))
}

#[allow(deprecated)]
fn fan(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<ProtoMessage> {
    let mut request = FanCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
        ..Default::default()
    };
    match capability {
        CapabilityKind::Switch => {
            request.has_state = true;
            request.state = boolean(value)?;
        }
        CapabilityKind::FanPercentage => {
            let count = (entity.features >> 8).max(1);
            request.has_speed_level = true;
            request.speed_level = ((number_value(value)? / 100.0) * f64::from(count))
                .round()
                .clamp(1.0, f64::from(count)) as i32;
        }
        CapabilityKind::FanOscillating => {
            request.has_oscillating = true;
            request.oscillating = boolean(value)?;
        }
        CapabilityKind::FanDirection => {
            request.has_direction = true;
            request.direction = i32::from(text(value)? == "reverse");
        }
        CapabilityKind::FanPresetMode => {
            request.has_preset_mode = true;
            request.preset_mode = text(value)?.into();
        }
        _ => anyhow::bail!("unsupported ESPHome fan capability"),
    }
    Ok(ProtoMessage::FanCommandRequest(request))
}

#[allow(deprecated)]
fn climate(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<ProtoMessage> {
    let mut request = ClimateCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
        ..Default::default()
    };
    match capability {
        CapabilityKind::HvacMode => {
            request.has_mode = true;
            request.mode = match text(value)? {
                "heat_cool" => 1,
                "cool" => 2,
                "heat" => 3,
                "fan_only" => 4,
                "dry" => 5,
                "auto" => 6,
                _ => 0,
            };
        }
        CapabilityKind::TargetTemperature => {
            request.has_target_temperature = true;
            request.target_temperature = number_value(value)? as f32;
        }
        CapabilityKind::TargetTemperatureLow => {
            request.has_target_temperature_low = true;
            request.target_temperature_low = number_value(value)? as f32;
        }
        CapabilityKind::TargetTemperatureHigh => {
            request.has_target_temperature_high = true;
            request.target_temperature_high = number_value(value)? as f32;
        }
        CapabilityKind::TargetHumidity => {
            request.has_target_humidity = true;
            request.target_humidity = number_value(value)? as f32;
        }
        _ => anyhow::bail!("unsupported ESPHome climate capability"),
    }
    Ok(ProtoMessage::ClimateCommandRequest(request))
}

fn number(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    Ok(ProtoMessage::NumberCommandRequest(NumberCommandRequest {
        key: entity.key,
        state: number_value(value)? as f32,
        device_id: entity.device_id,
    }))
}
fn select(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    Ok(ProtoMessage::SelectCommandRequest(SelectCommandRequest {
        key: entity.key,
        state: text(value)?.into(),
        device_id: entity.device_id,
    }))
}
fn button(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    anyhow::ensure!(text(value)? == "press", "button command must be press");
    Ok(ProtoMessage::ButtonCommandRequest(ButtonCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
    }))
}

fn lock(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    let command = match text(value)? {
        "unlock" => 0,
        "lock" => 1,
        "open" => 2,
        _ => anyhow::bail!("unsupported lock command"),
    };
    Ok(ProtoMessage::LockCommandRequest(LockCommandRequest {
        key: entity.key,
        command,
        device_id: entity.device_id,
        ..Default::default()
    }))
}

fn media(
    entity: &Entity,
    capability: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<ProtoMessage> {
    let mut request = MediaPlayerCommandRequest {
        key: entity.key,
        device_id: entity.device_id,
        ..Default::default()
    };
    match capability {
        CapabilityKind::MediaState => {
            request.has_command = true;
            request.command = match text(value)? {
                "play" => 0,
                "pause" => 1,
                "stop" => 2,
                "toggle" => 5,
                "on" => 12,
                "off" => 13,
                _ => anyhow::bail!("unsupported media command"),
            };
        }
        CapabilityKind::MediaVolume => {
            request.has_volume = true;
            request.volume = percent(value)?;
        }
        CapabilityKind::MediaMuted => {
            request.has_command = true;
            request.command = if boolean(value)? { 3 } else { 4 };
        }
        CapabilityKind::MediaSource => {
            request.has_media_url = true;
            request.media_url = text(value)?.into();
        }
        _ => anyhow::bail!("unsupported ESPHome media capability"),
    }
    Ok(ProtoMessage::MediaPlayerCommandRequest(request))
}

fn alarm(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    let command = match text(value)? {
        "disarm" => 0,
        "arm_away" => 1,
        "arm_home" => 2,
        "arm_night" => 3,
        "arm_vacation" => 4,
        "arm_custom_bypass" => 5,
        "trigger" => 6,
        _ => anyhow::bail!("unsupported alarm command"),
    };
    Ok(ProtoMessage::AlarmControlPanelCommandRequest(
        AlarmControlPanelCommandRequest {
            key: entity.key,
            command,
            device_id: entity.device_id,
            ..Default::default()
        },
    ))
}

fn text_command(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    Ok(ProtoMessage::TextCommandRequest(TextCommandRequest {
        key: entity.key,
        state: text(value)?.into(),
        device_id: entity.device_id,
    }))
}

fn valve(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    Ok(ProtoMessage::ValveCommandRequest(ValveCommandRequest {
        key: entity.key,
        has_position: true,
        position: percent(value)?,
        stop: false,
        device_id: entity.device_id,
    }))
}
fn update(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    Ok(ProtoMessage::UpdateCommandRequest(UpdateCommandRequest {
        key: entity.key,
        command: if boolean(value)? { 1 } else { 2 },
        device_id: entity.device_id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::ObservedCapability;

    fn entity(kind: EntityKind) -> Entity {
        Entity {
            key: 9,
            device_id: 2,
            kind,
            object_id: "test".into(),
            name: "Test".into(),
            device_class: String::new(),
            unit: None,
            options: Vec::new(),
            features: 0,
        }
    }

    #[test]
    fn encodes_switch_commands() {
        let message = encode(
            &entity(EntityKind::Switch),
            &CapabilityKind::Switch,
            &CapabilityValue::Boolean(true),
            &[],
        )
        .expect("command");
        assert!(
            matches!(message, ProtoMessage::SwitchCommandRequest(value) if value.state && value.key == 9)
        );
    }

    #[test]
    fn preserves_other_hsv_channels_for_color_commands() {
        let context = vec![ObservedCapability {
            name: None,
            kind: CapabilityKind::ColorSaturation,
            value: CapabilityValue::Number(50.0),
            unit: None,
            writable: true,
            options: Vec::new(),
        }];
        let message = encode(
            &entity(EntityKind::Light),
            &CapabilityKind::ColorHue,
            &CapabilityValue::Number(120.0),
            &context,
        )
        .expect("command");
        assert!(
            matches!(message, ProtoMessage::LightCommandRequest(value) if value.has_rgb && value.green > value.red)
        );
    }
}
