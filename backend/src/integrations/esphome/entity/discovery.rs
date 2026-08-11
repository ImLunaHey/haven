use super::{Entity, EntityKind, color_features, entity, feature_bits, optional};
use esphome_native_api::parser::ProtoMessage;

pub(super) fn actuators(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesCoverResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Cover,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            feature_bits(&[
                (value.supports_position, 1),
                (value.supports_tilt, 2),
                (value.supports_stop, 4),
            ]),
        )),
        ProtoMessage::ListEntitiesFanResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Fan,
            &value.object_id,
            &value.name,
            "fan",
            None,
            value.supported_preset_modes.clone(),
            feature_bits(&[
                (value.supports_speed, 1),
                (value.supports_oscillation, 2),
                (value.supports_direction, 4),
            ]) | (u32::try_from(value.supported_speed_count).unwrap_or_default() << 8),
        )),
        ProtoMessage::ListEntitiesLightResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Light,
            &value.object_id,
            &value.name,
            "light",
            None,
            value.effects.clone(),
            color_features(&value.supported_color_modes),
        )),
        ProtoMessage::ListEntitiesSwitchResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Switch,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            0,
        )),
        _ => None,
    }
}

pub(super) fn sensors(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesBinarySensorResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::BinarySensor,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesSensorResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Sensor,
            &value.object_id,
            &value.name,
            &value.device_class,
            optional(&value.unit_of_measurement),
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesTextSensorResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::TextSensor,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            0,
        )),
        _ => None,
    }
}

pub(super) fn controls(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesClimateResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Climate,
            &value.object_id,
            &value.name,
            "climate",
            Some("°C".into()),
            Vec::new(),
            feature_bits(&[
                (value.supports_current_temperature, 1),
                (value.supports_two_point_target_temperature, 2),
                (value.supports_action, 4),
                (value.supports_current_humidity, 8),
                (value.supports_target_humidity, 16),
            ]),
        )),
        ProtoMessage::ListEntitiesNumberResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Number,
            &value.object_id,
            &value.name,
            &value.device_class,
            optional(&value.unit_of_measurement),
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesSelectResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Select,
            &value.object_id,
            &value.name,
            "select",
            None,
            value.options.clone(),
            0,
        )),
        _ => None,
    }
}

pub(super) fn security_and_media(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesLockResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Lock,
            &value.object_id,
            &value.name,
            "lock",
            None,
            Vec::new(),
            u32::from(value.supports_open),
        )),
        ProtoMessage::ListEntitiesButtonResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Button,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesMediaPlayerResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::MediaPlayer,
            &value.object_id,
            &value.name,
            "media_player",
            None,
            Vec::new(),
            value.feature_flags,
        )),
        ProtoMessage::ListEntitiesAlarmControlPanelResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Alarm,
            &value.object_id,
            &value.name,
            "alarm",
            None,
            Vec::new(),
            value.supported_features,
        )),
        _ => None,
    }
}

pub(super) fn temporal(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesTextResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Text,
            &value.object_id,
            &value.name,
            "text",
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesDateResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Date,
            &value.object_id,
            &value.name,
            "date",
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesTimeResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Time,
            &value.object_id,
            &value.name,
            "time",
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesDateTimeResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::DateTime,
            &value.object_id,
            &value.name,
            "timestamp",
            None,
            Vec::new(),
            0,
        )),
        ProtoMessage::ListEntitiesUpdateResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Update,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            Vec::new(),
            0,
        )),
        _ => None,
    }
}

pub(super) fn events(message: &ProtoMessage) -> Option<Entity> {
    match message {
        ProtoMessage::ListEntitiesEventResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Event,
            &value.object_id,
            &value.name,
            &value.device_class,
            None,
            value.event_types.clone(),
            0,
        )),
        ProtoMessage::ListEntitiesValveResponse(value) => Some(entity(
            value.key,
            value.device_id,
            EntityKind::Valve,
            &value.object_id,
            &value.name,
            &value.device_class,
            Some("%".into()),
            Vec::new(),
            feature_bits(&[(value.supports_position, 1), (value.supports_stop, 2)]),
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use esphome_native_api::proto::ListEntitiesSensorResponse;

    #[test]
    fn maps_sensor_discovery_without_leaking_protocol_types() {
        let message = ProtoMessage::ListEntitiesSensorResponse(ListEntitiesSensorResponse {
            object_id: "office_temperature".into(),
            key: 12,
            name: "Office temperature".into(),
            unit_of_measurement: "°C".into(),
            device_class: "temperature".into(),
            device_id: 2,
            ..Default::default()
        });
        let entity = sensors(&message).expect("entity");
        assert_eq!(entity.kind, EntityKind::Sensor);
        assert_eq!(entity.unit.as_deref(), Some("°C"));
        assert_eq!(entity.name, "Office temperature");
    }
}
