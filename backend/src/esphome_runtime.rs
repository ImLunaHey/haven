use crate::{
    AppState,
    config::{EspHomeConfig, EspHomeDeviceConfig},
    esphome_connection,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::esphome::{self, Entity},
};
use anyhow::{Context, Result};
use esphome_native_api::{
    parser::ProtoMessage,
    proto::{DeviceInfoResponse, SubscribeStatesRequest},
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use tokio::{sync::RwLock, task::JoinHandle, time::Duration};

type KnownAddresses = Arc<RwLock<HashMap<String, HashSet<String>>>>;
type NodeStatuses = Arc<RwLock<HashMap<String, String>>>;

pub(crate) async fn esphome_adapter(state: AppState) {
    let known = KnownAddresses::default();
    let statuses = NodeStatuses::default();
    let mut tasks = HashMap::<String, JoinHandle<()>>::new();
    let mut previous = None;
    loop {
        let config = state.config.load().esphome.clone();
        if previous.as_ref() != Some(&config) {
            stop_tasks(&state, &known, &mut tasks).await;
            statuses.write().await.clear();
            if config.enabled {
                for device in config.devices.clone() {
                    let task_state = state.clone();
                    let task_config = config.clone();
                    let task_known = known.clone();
                    let task_statuses = statuses.clone();
                    tasks.insert(
                        device.id.clone(),
                        tokio::spawn(async move {
                            supervise_node(
                                task_state,
                                task_config,
                                device,
                                task_known,
                                task_statuses,
                            )
                            .await;
                        }),
                    );
                }
            }
            previous = Some(config.clone());
        }
        let node_statuses = statuses.read().await;
        *state.esphome_status.write().await = aggregate_status(&config, &node_statuses);
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn stop_tasks(
    state: &AppState,
    known: &KnownAddresses,
    tasks: &mut HashMap<String, JoinHandle<()>>,
) {
    for (_, task) in tasks.drain() {
        task.abort();
    }
    let previous = std::mem::take(&mut *known.write().await);
    for (node, addresses) in previous {
        state.esphome.remove_node(&node).await;
        for address in addresses {
            ingest_availability(state, &address, false, "esphome").await;
        }
    }
}

async fn supervise_node(
    state: AppState,
    config: EspHomeConfig,
    device: EspHomeDeviceConfig,
    known: KnownAddresses,
    statuses: NodeStatuses,
) {
    loop {
        statuses
            .write()
            .await
            .insert(device.id.clone(), "connecting".into());
        if let Err(error) = run_node(&state, &config, &device, &known, &statuses).await {
            tracing::warn!(node = %device.id, %error, "ESPHome connection ended");
            statuses
                .write()
                .await
                .insert(device.id.clone(), format!("error: {error}"));
        }
        state.esphome.remove_node(&device.id).await;
        let addresses = known
            .read()
            .await
            .get(&device.id)
            .cloned()
            .unwrap_or_default();
        for address in addresses {
            ingest_availability(&state, &address, false, "esphome").await;
        }
        tokio::time::sleep(Duration::from_secs(config.reconnect_seconds)).await;
    }
}

async fn run_node(
    state: &AppState,
    config: &EspHomeConfig,
    device: &EspHomeDeviceConfig,
    known: &KnownAddresses,
    statuses: &NodeStatuses,
) -> Result<()> {
    let mut session = esphome_connection::open(config, device).await?;
    let sender = session.sender.clone();
    let info = session.info;
    let entities = session.entities;
    state
        .esphome
        .replace_node(&device.id, sender.clone(), &entities)
        .await;
    let addresses = entities
        .iter()
        .map(|entity| esphome::address(&device.id, entity))
        .collect::<HashSet<_>>();
    known.write().await.insert(device.id.clone(), addresses);
    seed_stateless_entities(state, device, &info, &entities).await;
    sender
        .send(ProtoMessage::SubscribeStatesRequest(
            SubscribeStatesRequest {},
        ))
        .await
        .context("could not subscribe to ESPHome state")?;
    statuses.write().await.insert(
        device.id.clone(),
        format!("connected ({} entities)", entities.len()),
    );
    let index = esphome::entity_index(&entities);
    loop {
        match session.receiver.recv().await {
            Ok(message) => {
                if let Some(entity_state) = esphome::state_from_message(&message, &index) {
                    ingest_entity_state(state, device, &info, entity_state).await;
                }
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                tracing::warn!(node = %device.id, count, "ESPHome state receiver lagged");
            }
            Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                anyhow::bail!("ESPHome connection closed")
            }
        }
    }
}

async fn seed_stateless_entities(
    state: &AppState,
    device: &EspHomeDeviceConfig,
    info: &Option<DeviceInfoResponse>,
    entities: &[Entity],
) {
    for entity in entities {
        let observations = esphome::initial_observations(entity);
        if observations.is_empty() {
            continue;
        }
        let address = esphome::address(&device.id, entity);
        state.esphome.record_state(&address, &observations).await;
        ingest(state, device, info, entity, observations).await;
    }
}

async fn ingest_entity_state(
    state: &AppState,
    device: &EspHomeDeviceConfig,
    info: &Option<DeviceInfoResponse>,
    entity_state: esphome::EntityState,
) {
    let address = esphome::address(&device.id, &entity_state.entity);
    state
        .esphome
        .record_state(&address, &entity_state.observations)
        .await;
    ingest(
        state,
        device,
        info,
        &entity_state.entity,
        entity_state.observations,
    )
    .await;
}

async fn ingest(
    state: &AppState,
    device: &EspHomeDeviceConfig,
    info: &Option<DeviceInfoResponse>,
    entity: &Entity,
    observations: Vec<crate::integrations::ObservedCapability>,
) {
    let (manufacturer, model) = info
        .as_ref()
        .map(|info| (nonempty(&info.manufacturer), nonempty(&info.model)))
        .unwrap_or_default();
    ingest_observations_with_metadata(
        state,
        &esphome::address(&device.id, entity),
        &format!("{} · {}", device.name, entity.name),
        "esphome",
        None,
        manufacturer.or_else(|| Some("ESPHome".into())),
        model,
        observations,
    )
    .await;
}

fn aggregate_status(config: &EspHomeConfig, statuses: &HashMap<String, String>) -> String {
    if !config.enabled {
        return "disabled".into();
    }
    if config.devices.is_empty() {
        return "unconfigured".into();
    }
    let connected = statuses
        .values()
        .filter(|status| status.starts_with("connected"))
        .count();
    if connected == config.devices.len() {
        format!("connected ({connected} nodes)")
    } else if connected > 0 {
        format!("degraded ({connected}/{} nodes)", config.devices.len())
    } else {
        statuses
            .values()
            .find(|status| status.starts_with("error:"))
            .cloned()
            .unwrap_or_else(|| "connecting".into())
    }
}

fn nonempty(value: &str) -> Option<String> {
    (!value.trim().is_empty()).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_partial_connectivity_as_degraded() {
        let config = EspHomeConfig {
            enabled: true,
            devices: vec![node("one"), node("two")],
            ..EspHomeConfig::default()
        };
        let statuses = HashMap::from([
            ("one".into(), "connected (4 entities)".into()),
            ("two".into(), "connecting".into()),
        ]);
        assert_eq!(aggregate_status(&config, &statuses), "degraded (1/2 nodes)");
    }

    fn node(id: &str) -> EspHomeDeviceConfig {
        EspHomeDeviceConfig {
            id: id.into(),
            name: id.into(),
            host: format!("{id}.local"),
            ..EspHomeDeviceConfig::default()
        }
    }
}
