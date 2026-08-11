use crate::{
    AppState,
    config::{WledConfig, WledDeviceConfig},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::wled::{self, WledClient, WledSnapshot},
};
use futures::{SinkExt, StreamExt};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use tokio::{sync::RwLock, task::JoinHandle, time::Duration};
use tokio_tungstenite::tungstenite::Message;

type Health = Arc<RwLock<HashMap<String, bool>>>;

pub(crate) async fn wled_adapter(state: AppState) {
    let mut previous = None;
    let mut workers = HashMap::<String, JoinHandle<()>>::new();
    let health = Health::default();
    loop {
        let config = state.config.load().wled.clone();
        if previous.as_ref() != Some(&config) {
            for (_, worker) in workers.drain() {
                worker.abort();
            }
            health.write().await.clear();
            reconcile(&state, &config).await;
            spawn_workers(&state, &config, &health, &mut workers).await;
            previous = Some(config.clone());
        }
        publish_status(&state, &config, &health).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn spawn_workers(
    state: &AppState,
    config: &WledConfig,
    health: &Health,
    workers: &mut HashMap<String, JoinHandle<()>>,
) {
    if !config.enabled {
        return;
    }
    for device in &config.devices {
        health.write().await.insert(device.id.clone(), false);
        let id = device.id.clone();
        let state = state.clone();
        let config = config.clone();
        let device = device.clone();
        let health = health.clone();
        workers.insert(
            id,
            tokio::spawn(async move { supervise_device(state, config, device, health).await }),
        );
    }
}

async fn supervise_device(
    state: AppState,
    config: WledConfig,
    device: WledDeviceConfig,
    health: Health,
) {
    let client = match wled::client(&device, &config) {
        Ok(client) => client,
        Err(error) => {
            tracing::warn!(device = %device.id, %error, "could not create WLED client");
            return;
        }
    };
    loop {
        match wled::observe(&client, &device).await {
            Ok(observation) => {
                health.write().await.insert(device.id.clone(), true);
                ingest(&state, &observation).await;
                if let Err(error) =
                    stream_updates(&state, &device, &client, observation.snapshot).await
                {
                    tracing::warn!(device = %device.id, %error, "WLED live stream disconnected");
                }
            }
            Err(error) => tracing::warn!(device = %device.id, %error, "WLED poll failed"),
        }
        health.write().await.insert(device.id.clone(), false);
        mark_unavailable(&state, &device.id).await;
        tokio::time::sleep(Duration::from_secs(config.reconnect_seconds)).await;
    }
}

async fn stream_updates(
    state: &AppState,
    device: &WledDeviceConfig,
    client: &WledClient,
    mut snapshot: WledSnapshot,
) -> anyhow::Result<()> {
    let (mut socket, _) =
        tokio_tungstenite::connect_async(client.websocket_url()?.as_str()).await?;
    socket.send(Message::Text(r#"{"v":true}"#.into())).await?;
    let mut poll =
        tokio::time::interval(Duration::from_secs(state.config.load().wled.poll_seconds));
    poll.tick().await;
    loop {
        tokio::select! {
            message = socket.next() => {
                let message = message.ok_or_else(|| anyhow::anyhow!("WLED closed its WebSocket"))??;
                if let Some(value) = message_json(message)? {
                    merge_message(&mut snapshot, value);
                    let observation = wled::observe_snapshot(device, snapshot.clone());
                    ingest(state, &observation).await;
                }
            }
            _ = poll.tick() => {
                let observation = wled::observe(client, device).await?;
                snapshot = observation.snapshot.clone();
                ingest(state, &observation).await;
            }
        }
    }
}

fn message_json(message: Message) -> anyhow::Result<Option<serde_json::Value>> {
    match message {
        Message::Text(value) => Ok(Some(serde_json::from_str(&value)?)),
        Message::Binary(value) => Ok(Some(serde_json::from_slice(&value)?)),
        Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => Ok(None),
        Message::Close(_) => anyhow::bail!("WLED closed its WebSocket"),
    }
}

fn merge_message(snapshot: &mut WledSnapshot, value: serde_json::Value) {
    if let Some(state) = value.get("state") {
        snapshot.state = state.clone();
    } else if value.get("seg").is_some() || value.get("on").is_some() {
        snapshot.state = value.clone();
    }
    if let Some(info) = value.get("info") {
        snapshot.info = info.clone();
    }
}

async fn ingest(state: &AppState, observation: &wled::Observation) {
    for batch in &observation.batches {
        ingest_observations_with_metadata(
            state,
            &batch.address,
            &batch.name,
            "wled",
            None,
            Some("WLED".into()),
            observation.model.clone(),
            batch.observations.clone(),
        )
        .await;
    }
}

async fn mark_unavailable(state: &AppState, id: &str) {
    let addresses = state
        .discoveries
        .read()
        .await
        .iter()
        .filter(|discovery| {
            discovery.protocol == "wled"
                && wled::parse_address(&discovery.address)
                    .is_ok_and(|(configured, _)| configured == id)
        })
        .map(|discovery| discovery.address.clone())
        .collect::<Vec<_>>();
    for address in addresses {
        ingest_availability(state, &address, false, "wled").await;
    }
}

async fn reconcile(state: &AppState, config: &WledConfig) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "wled"
            || wled::parse_address(&discovery.address).is_ok_and(|(id, _)| configured.contains(id))
    });
}

async fn publish_status(state: &AppState, config: &WledConfig, health: &Health) {
    let status = if !config.enabled {
        "disabled"
    } else if config.devices.is_empty() {
        "unconfigured"
    } else {
        let connected = health
            .read()
            .await
            .values()
            .filter(|connected| **connected)
            .count();
        if connected == config.devices.len() {
            "connected"
        } else if connected == 0 {
            "error"
        } else {
            "degraded"
        }
    };
    *state.wled_status.write().await = status.into();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_messages_replace_state_without_losing_catalogues() {
        let mut snapshot = WledSnapshot {
            state: serde_json::json!({}),
            info: serde_json::json!({}),
            effects: vec!["Solid".into()],
            palettes: vec![],
            presets: vec![],
        };
        merge_message(
            &mut snapshot,
            serde_json::json!({"state":{"on":true,"seg":[]}}),
        );
        assert_eq!(snapshot.state["on"], true);
        assert_eq!(snapshot.effects, ["Solid"]);
    }
}
