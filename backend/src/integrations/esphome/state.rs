use super::{Entity, EntityKind};
use crate::integrations::ObservedCapability;
use esphome_native_api::parser::ProtoMessage;
use std::collections::HashMap;

mod auxiliary;
mod controls;
mod helpers;
mod outputs;
mod sensors;
mod temporal;

pub(super) type EntityKey = (EntityKind, u32, u32);

#[derive(Debug, Clone)]
pub struct EntityState {
    pub entity: Entity,
    pub observations: Vec<ObservedCapability>,
}

pub fn entity_index(entities: &[Entity]) -> HashMap<EntityKey, Entity> {
    entities
        .iter()
        .cloned()
        .map(|entity| ((entity.kind, entity.device_id, entity.key), entity))
        .collect()
}

pub fn state_from_message(
    message: &ProtoMessage,
    entities: &HashMap<EntityKey, Entity>,
) -> Option<EntityState> {
    sensors::decode(message, entities)
        .or_else(|| outputs::decode(message, entities))
        .or_else(|| controls::decode(message, entities))
        .or_else(|| auxiliary::decode(message, entities))
        .or_else(|| temporal::decode(message, entities))
}

pub fn initial_observations(entity: &Entity) -> Vec<ObservedCapability> {
    if entity.kind == EntityKind::Button {
        return vec![helpers::text(
            crate::domain::CapabilityKind::ButtonEvent,
            "press".into(),
            true,
            vec!["press".into()],
        )];
    }
    Vec::new()
}

pub(super) fn mapped<T>(
    entities: &HashMap<EntityKey, Entity>,
    kind: EntityKind,
    device_id: u32,
    key: u32,
    value: &T,
    mapper: impl FnOnce(&Entity, &T) -> Vec<ObservedCapability>,
) -> Option<EntityState> {
    let entity = entities.get(&(kind, device_id, key))?.clone();
    Some(EntityState {
        observations: mapper(&entity, value),
        entity,
    })
}
