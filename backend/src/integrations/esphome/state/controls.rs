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
        ProtoMessage::NumberStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Number,
            value.device_id,
            value.key,
            value,
            |entity, value| {
                vec![helpers::number(
                    helpers::sensor_kind(&entity.device_class, entity.unit.as_deref()),
                    f64::from(value.state),
                    entity.unit.as_deref(),
                    true,
                )]
            },
        ),
        ProtoMessage::SelectStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Select,
            value.device_id,
            value.key,
            value,
            |entity, value| {
                vec![helpers::text(
                    CapabilityKind::Enumeration,
                    value.state.clone(),
                    true,
                    entity.options.clone(),
                )]
            },
        ),
        ProtoMessage::LockStateResponse(value) => mapped(
            entities,
            EntityKind::Lock,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::Lock,
                    lock_state(value.state).into(),
                    true,
                    vec!["lock".into(), "unlock".into(), "open".into()],
                )]
            },
        ),
        ProtoMessage::AlarmControlPanelStateResponse(value) => mapped(
            entities,
            EntityKind::Alarm,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::AlarmState,
                    alarm_state(value.state).into(),
                    true,
                    vec![
                        "disarm".into(),
                        "arm_away".into(),
                        "arm_home".into(),
                        "arm_night".into(),
                    ],
                )]
            },
        ),
        _ => None,
    }
}

fn lock_state(value: i32) -> &'static str {
    match value {
        1 => "locked",
        2 => "unlocked",
        3 => "jammed",
        4 => "locking",
        5 => "unlocking",
        _ => "unknown",
    }
}
fn alarm_state(value: i32) -> &'static str {
    match value {
        1 => "disarmed",
        2 => "armed_home",
        3 => "armed_away",
        4 => "armed_night",
        5 => "armed_vacation",
        6 => "armed_custom_bypass",
        7 => "pending",
        8 => "arming",
        9 => "disarming",
        10 => "triggered",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_security_states_to_human_terms() {
        assert_eq!(lock_state(1), "locked");
        assert_eq!(alarm_state(10), "triggered");
    }
}
