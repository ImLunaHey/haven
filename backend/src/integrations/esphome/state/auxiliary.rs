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
        ProtoMessage::MediaPlayerStateResponse(value) => mapped(
            entities,
            EntityKind::MediaPlayer,
            value.device_id,
            value.key,
            value,
            |_entity, value| media(value),
        ),
        ProtoMessage::EventResponse(value) => mapped(
            entities,
            EntityKind::Event,
            value.device_id,
            value.key,
            value,
            |entity, value| {
                vec![helpers::text(
                    CapabilityKind::ButtonEvent,
                    value.event_type.clone(),
                    false,
                    entity.options.clone(),
                )]
            },
        ),
        ProtoMessage::ValveStateResponse(value) => mapped(
            entities,
            EntityKind::Valve,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::number(
                    CapabilityKind::ValvePosition,
                    f64::from(value.position) * 100.0,
                    Some("%"),
                    true,
                )]
            },
        ),
        ProtoMessage::UpdateStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Update,
            value.device_id,
            value.key,
            value,
            |_entity, value| update(value),
        ),
        ProtoMessage::TextStateResponse(value) if !value.missing_state => mapped(
            entities,
            EntityKind::Text,
            value.device_id,
            value.key,
            value,
            |_entity, value| {
                vec![helpers::text(
                    CapabilityKind::Text,
                    value.state.clone(),
                    true,
                    Vec::new(),
                )]
            },
        ),
        _ => None,
    }
}

fn media(value: &esphome_native_api::proto::MediaPlayerStateResponse) -> Vec<ObservedCapability> {
    vec![
        helpers::text(
            CapabilityKind::MediaState,
            match value.state {
                2 => "playing",
                3 => "paused",
                4 => "announcing",
                1 => "idle",
                6 => "on",
                _ => "off",
            }
            .into(),
            true,
            vec![
                "play".into(),
                "pause".into(),
                "stop".into(),
                "toggle".into(),
                "on".into(),
                "off".into(),
            ],
        ),
        helpers::number(
            CapabilityKind::MediaVolume,
            f64::from(value.volume) * 100.0,
            Some("%"),
            true,
        ),
        helpers::boolean(CapabilityKind::MediaMuted, value.muted, true),
    ]
}

fn update(value: &esphome_native_api::proto::UpdateStateResponse) -> Vec<ObservedCapability> {
    vec![
        helpers::boolean(
            CapabilityKind::UpdateAvailable,
            value.current_version != value.latest_version,
            false,
        ),
        helpers::text(
            CapabilityKind::UpdateVersion,
            value.latest_version.clone(),
            false,
            Vec::new(),
        ),
        helpers::number(
            CapabilityKind::UpdateProgress,
            f64::from(value.progress),
            Some("%"),
            false,
        ),
        helpers::boolean(CapabilityKind::UpdateInstalling, value.in_progress, true),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::esphome::entity_index;
    use esphome_native_api::proto::MediaPlayerStateResponse;

    #[test]
    fn exposes_rich_media_controls() {
        let entity = Entity {
            key: 3,
            device_id: 0,
            kind: EntityKind::MediaPlayer,
            object_id: "speaker".into(),
            name: "Speaker".into(),
            device_class: String::new(),
            unit: None,
            options: Vec::new(),
            features: 0,
        };
        let state = decode(
            &ProtoMessage::MediaPlayerStateResponse(MediaPlayerStateResponse {
                key: 3,
                state: 2,
                volume: 0.4,
                muted: false,
                device_id: 0,
            }),
            &entity_index(&[entity]),
        )
        .expect("state");
        assert!(
            state
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::MediaVolume)
        );
    }
}
