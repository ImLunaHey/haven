use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result};
use esphome_native_api::parser::ProtoMessage;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{RwLock, mpsc};

mod commands;
mod entity;
mod state;

pub use entity::{Entity, EntityKind, entity_from_message};
pub use state::{EntityState, entity_index, initial_observations, state_from_message};

#[derive(Clone, Default)]
pub struct EspHomeService {
    targets: Arc<RwLock<HashMap<String, CommandTarget>>>,
    states: Arc<RwLock<HashMap<String, Vec<ObservedCapability>>>>,
}

#[derive(Clone)]
struct CommandTarget {
    sender: mpsc::Sender<ProtoMessage>,
    entity: Entity,
}

impl EspHomeService {
    pub async fn replace_node(
        &self,
        node_id: &str,
        sender: mpsc::Sender<ProtoMessage>,
        entities: &[Entity],
    ) {
        let prefix = format!("esphome:{node_id}:");
        let mut targets = self.targets.write().await;
        targets.retain(|address, _| !address.starts_with(&prefix));
        for entity in entities {
            targets.insert(
                address(node_id, entity),
                CommandTarget {
                    sender: sender.clone(),
                    entity: entity.clone(),
                },
            );
        }
    }

    pub async fn remove_node(&self, node_id: &str) {
        let prefix = format!("esphome:{node_id}:");
        self.targets
            .write()
            .await
            .retain(|address, _| !address.starts_with(&prefix));
        self.states
            .write()
            .await
            .retain(|address, _| !address.starts_with(&prefix));
    }

    pub async fn record_state(&self, address: &str, observations: &[ObservedCapability]) {
        self.states
            .write()
            .await
            .insert(address.to_owned(), observations.to_vec());
    }

    pub async fn command(
        &self,
        address: &str,
        capability: &CapabilityKind,
        value: &CapabilityValue,
    ) -> Result<()> {
        let target = self
            .targets
            .read()
            .await
            .get(address)
            .cloned()
            .context("ESPHome entity is not connected")?;
        let context = self
            .states
            .read()
            .await
            .get(address)
            .cloned()
            .unwrap_or_default();
        let message = commands::encode(&target.entity, capability, value, &context)?;
        target
            .sender
            .send(message)
            .await
            .context("ESPHome connection closed before command was sent")
    }
}

pub fn address(node_id: &str, entity: &Entity) -> String {
    format!(
        "esphome:{node_id}:{}:{}:{}",
        entity.kind.slug(),
        entity.device_id,
        entity.key
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_stable_component_addresses() {
        let entity = Entity {
            key: 42,
            device_id: 3,
            kind: EntityKind::Switch,
            object_id: "relay".into(),
            name: "Relay".into(),
            device_class: String::new(),
            unit: None,
            options: Vec::new(),
            features: 0,
        };
        assert_eq!(address("laundry", &entity), "esphome:laundry:switch:3:42");
    }
}
