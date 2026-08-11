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
        ProtoMessage::DateStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Date,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::Date,
                    format!("{:04}-{:02}-{:02}", value.year, value.month, value.day),
                    true,
                    Vec::new(),
                )]
            },
        ),
        ProtoMessage::TimeStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Time,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::Timestamp,
                    format!("{:02}:{:02}:{:02}", value.hour, value.minute, value.second),
                    true,
                    Vec::new(),
                )]
            },
        ),
        ProtoMessage::DateTimeStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::DateTime,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::number(
                    CapabilityKind::Timestamp,
                    f64::from(value.epoch_seconds),
                    Some("s"),
                    true,
                )]
            },
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::esphome::entity_index;
    use esphome_native_api::proto::DateStateResponse;

    #[test]
    fn formats_native_dates_for_controls() {
        let entity = Entity {
            key: 1,
            device_id: 0,
            kind: EntityKind::Date,
            object_id: "date".into(),
            name: "Date".into(),
            device_class: String::new(),
            unit: None,
            options: Vec::new(),
            features: 0,
        };
        let state = decode(
            &ProtoMessage::DateStateResponse(DateStateResponse {
                key: 1,
                missing_state: false,
                year: 2026,
                month: 8,
                day: 11,
                device_id: 0,
            }),
            &entity_index(&[entity]),
        )
        .expect("date state");
        assert!(
            matches!(&state.observations[0].value, crate::domain::CapabilityValue::Text(value) if value == "2026-08-11")
        );
    }
}
