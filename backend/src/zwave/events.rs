use std::{collections::HashSet, path::PathBuf};

use serde_json::Value;
use tokio::sync::mpsc;
use uuid::Uuid;

use super::{
    RawNode, RawReady, RawValue, RawValueUpdate, ZWaveObservationBatch, ZWaveService, ZWaveTarget,
    map_value, target_key,
};
use crate::domain::{ZWaveControllerState, ZWaveNodeSummary};

#[derive(Debug, Clone)]
pub(crate) enum RuntimeEvent {
    Observations(ZWaveObservationBatch),
    Availability { address: String, available: bool },
}

pub(super) async fn process_message(service: &ZWaveService, message: Value) {
    match message.get("type").and_then(Value::as_str) {
        Some("response") => process_response(service, message).await,
        Some("ready") => process_ready(service, message).await,
        Some("node") | Some("node_added") => process_node_message(service, message).await,
        Some("value") => process_value_message(service, message).await,
        Some("availability") => process_availability(service, &message).await,
        Some("node_removed") => process_removed(service, &message).await,
        Some("operation") => process_operation(service, &message).await,
        Some("error") => {
            let detail = message
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("Z-Wave driver error");
            service.set_error(detail).await;
        }
        _ => {}
    }
}

async fn process_response(service: &ZWaveService, message: Value) {
    let Some(id) = message
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
    else {
        return;
    };
    let Some(sender) = service.pending.lock().await.remove(&id) else {
        return;
    };
    let result = if message.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(message.get("result").cloned().unwrap_or(Value::Null))
    } else {
        Err(message
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("unknown Z-Wave driver error")
            .to_owned())
    };
    let _ = sender.send(result);
}

async fn process_ready(service: &ZWaveService, message: Value) {
    let Ok(ready) = serde_json::from_value::<RawReady>(message) else {
        return;
    };
    let nodes = ready.nodes.iter().map(node_summary).collect::<Vec<_>>();
    let backup_path = PathBuf::from(&service.active_config.read().await.network_backup);
    {
        let mut status = service.status.write().await;
        status.state = ZWaveControllerState::Ready;
        status.driver_version = ready.driver_version;
        status.home_id = ready.home_id.map(|id| format!("{id:08X}"));
        status.controller_node_id = ready.controller_node_id;
        status.nodes = nodes;
        status.backup_available = backup_path.exists();
        status.detail = format!("Connected locally with {} node(s).", status.nodes.len());
    }
    for node in ready.nodes {
        process_node(service, node).await;
    }
}

async fn process_node_message(service: &ZWaveService, message: Value) {
    let Some(node) = message.get("node").cloned() else {
        return;
    };
    let Ok(node) = serde_json::from_value::<RawNode>(node) else {
        return;
    };
    upsert_node_status(service, &node).await;
    process_node(service, node).await;
}

async fn process_value_message(service: &ZWaveService, message: Value) {
    let Ok(update) = serde_json::from_value::<RawValueUpdate>(message) else {
        return;
    };
    upsert_node_status(service, &update.node).await;
    process_value(service, &update.node, update.value).await;
}

async fn process_availability(service: &ZWaveService, message: &Value) {
    let (Some(node_id), Some(status)) = (
        message.get("node_id").and_then(Value::as_u64),
        message.get("status").and_then(Value::as_i64),
    ) else {
        return;
    };
    let Ok(node_id) = u16::try_from(node_id) else {
        return;
    };
    emit_node_availability(service, node_id, status != 3).await;
}

async fn process_removed(service: &ZWaveService, message: &Value) {
    let Some(node_id) = message.get("node_id").and_then(Value::as_u64) else {
        return;
    };
    let Ok(node_id) = u16::try_from(node_id) else {
        return;
    };
    emit_node_availability(service, node_id, false).await;
    service
        .status
        .write()
        .await
        .nodes
        .retain(|node| node.node_id != node_id);
    service
        .targets
        .write()
        .await
        .retain(|_, target| target.node_id != node_id);
    service.node_addresses.write().await.remove(&node_id);
}

async fn process_operation(service: &ZWaveService, message: &Value) {
    let operation = message
        .get("operation")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let state = message
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut status = service.status.write().await;
    if state == "started" {
        status.state = if operation == "inclusion" {
            ZWaveControllerState::Including
        } else {
            ZWaveControllerState::Excluding
        };
        status.detail = format!("Z-Wave {operation} is active. Put the device into pairing mode.");
    } else {
        status.state = ZWaveControllerState::Ready;
        status.detail = if state == "failed" {
            format!("Z-Wave {operation} failed. Check the device distance and reset state.")
        } else {
            format!("Z-Wave {operation} stopped.")
        };
    }
}

async fn process_node(service: &ZWaveService, node: RawNode) {
    for value in node.values.clone() {
        process_value(service, &node, value).await;
    }
}

async fn process_value(service: &ZWaveService, node: &RawNode, raw: RawValue) {
    let Some(observation) = map_value(&raw) else {
        return;
    };
    let endpoint = raw.value_id.endpoint.unwrap_or(0);
    let address = format!("node-{}-endpoint-{endpoint}", node.node_id);
    service
        .node_addresses
        .write()
        .await
        .entry(node.node_id)
        .or_default()
        .insert(address.clone());
    if observation.writable {
        service.targets.write().await.insert(
            target_key(&address, &observation.kind),
            ZWaveTarget {
                node_id: node.node_id,
                value_id: raw.value_id.clone(),
            },
        );
    }
    let endpoint_suffix = (endpoint > 0).then(|| format!(" · Endpoint {endpoint}"));
    let _ = service
        .observations
        .send(RuntimeEvent::Observations(ZWaveObservationBatch {
            address,
            name: format!("{}{}", node.name, endpoint_suffix.unwrap_or_default()),
            manufacturer: node.manufacturer.clone(),
            model: node.model.clone(),
            observations: vec![observation],
        }));
}

async fn upsert_node_status(service: &ZWaveService, node: &RawNode) {
    let summary = node_summary(node);
    let mut status = service.status.write().await;
    if let Some(current) = status
        .nodes
        .iter_mut()
        .find(|current| current.node_id == node.node_id)
    {
        *current = summary;
    } else {
        status.nodes.push(summary);
        status.nodes.sort_by_key(|node| node.node_id);
    }
}

fn node_summary(node: &RawNode) -> ZWaveNodeSummary {
    ZWaveNodeSummary {
        node_id: node.node_id,
        name: node.name.clone(),
        manufacturer: node.manufacturer.clone(),
        model: node.model.clone(),
        firmware_version: node.firmware_version.clone(),
        ready: node.ready,
        secure: node.highest_security_class.is_some_and(|class| class >= 0),
    }
}

async fn emit_node_availability(service: &ZWaveService, node_id: u16, available: bool) {
    let addresses = service
        .node_addresses
        .read()
        .await
        .get(&node_id)
        .cloned()
        .unwrap_or_else(|| HashSet::from([format!("node-{node_id}-endpoint-0")]));
    emit_availability(&service.observations, addresses, available);
}

fn emit_availability(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    addresses: HashSet<String>,
    available: bool,
) {
    for address in addresses {
        let _ = sender.send(RuntimeEvent::Availability { address, available });
    }
}

impl ZWaveService {
    pub(super) async fn mark_all_unavailable(&self) {
        let nodes = self.node_addresses.read().await.clone();
        for addresses in nodes.into_values() {
            emit_availability(&self.observations, addresses, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_is_emitted_for_every_known_endpoint() {
        let (sender, mut receiver) = mpsc::unbounded_channel();
        emit_availability(
            &sender,
            HashSet::from(["node-7-endpoint-0".into(), "node-7-endpoint-2".into()]),
            false,
        );
        let mut addresses = [receiver.try_recv(), receiver.try_recv()]
            .into_iter()
            .filter_map(|event| match event.ok()? {
                RuntimeEvent::Availability {
                    address,
                    available: false,
                } => Some(address),
                _ => None,
            })
            .collect::<Vec<_>>();
        addresses.sort();
        assert_eq!(addresses, vec!["node-7-endpoint-0", "node-7-endpoint-2"]);
    }
}
