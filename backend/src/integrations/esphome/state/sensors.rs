use super::{EntityKey, EntityState, helpers, mapped};
use crate::{
    domain::CapabilityKind,
    integrations::esphome::{Entity, EntityKind},
};
use esphome_native_api::parser::ProtoMessage;
use std::collections::HashMap;

pub(super) fn decode(
    message: &ProtoMessage,
    entities: &HashMap<EntityKey, Entity>,
) -> Option<EntityState> {
    match message {
        ProtoMessage::BinarySensorStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::BinarySensor,
            value.device_id,
            value.key,
            value,
            |entity, value| {
                vec![helpers::boolean(
                    helpers::binary_kind(&entity.device_class),
                    value.state,
                    false,
                )]
            },
        ),
        ProtoMessage::SensorStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Sensor,
            value.device_id,
            value.key,
            value,
            |entity, value| {
                vec![helpers::number(
                    helpers::sensor_kind(&entity.device_class, entity.unit.as_deref()),
                    f64::from(value.state),
                    entity.unit.as_deref(),
                    false,
                )]
            },
        ),
        ProtoMessage::SwitchStateResponse(value) => mapped(
            entities,
            EntityKind::Switch,
            value.device_id,
            value.key,
            value,
            |_entity, value| vec![helpers::boolean(CapabilityKind::Switch, value.state, true)],
        ),
        ProtoMessage::TextSensorStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::TextSensor,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::Text,
                    value.state.clone(),
                    false,
                    Vec::new(),
                )]
            },
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::CapabilityValue, integrations::esphome::entity_index};
    use esphome_native_api::proto::SensorStateResponse;

    #[test]
    fn maps_sensor_state_using_discovered_device_class() {
        let entity = Entity {
            key: 7,
            device_id: 1,
            kind: EntityKind::Sensor,
            object_id: "temperature".into(),
            name: "Temperature".into(),
            device_class: "temperature".into(),
            unit: Some("°C".into()),
            options: Vec::new(),
            features: 0,
        };
        let entities = entity_index(&[entity]);
        let state = decode(
            &ProtoMessage::SensorStateResponse(SensorStateResponse {
                key: 7,
                state: 22.4,
                missing_state: false,
                device_id: 1,
            }),
            &entities,
        )
        .expect("state");
        assert_eq!(state.observations[0].kind, CapabilityKind::Temperature);
        assert!(
            matches!(state.observations[0].value, CapabilityValue::Number(value) if (value - 22.4).abs() < 0.01)
        );
    }
}
