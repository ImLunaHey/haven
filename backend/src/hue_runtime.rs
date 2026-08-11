use crate::{
    AppState,
    config::{HueBridgeConfig, HueConfig},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::hue::{self, HueClient},
};
use futures::StreamExt;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use tokio::{sync::RwLock, task::JoinHandle, time::Duration};

type Health = Arc<RwLock<HashMap<String, bool>>>;

pub(crate) async fn hue_adapter(state: AppState) {
    let mut previous = None;
    let mut workers = HashMap::<String, JoinHandle<()>>::new();
    let health = Health::default();
    loop {
        let config = state.config.load().hue.clone();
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
    config: &HueConfig,
    health: &Health,
    workers: &mut HashMap<String, JoinHandle<()>>,
) {
    if !config.enabled {
        return;
    }
    for bridge in &config.bridges {
        health.write().await.insert(bridge.id.clone(), false);
        let id = bridge.id.clone();
        let state = state.clone();
        let config = config.clone();
        let bridge = bridge.clone();
        let health = health.clone();
        workers.insert(
            id,
            tokio::spawn(async move { supervise_bridge(state, config, bridge, health).await }),
        );
    }
}

async fn supervise_bridge(
    state: AppState,
    config: HueConfig,
    bridge: HueBridgeConfig,
    health: Health,
) {
    let client = match hue::client(&bridge, &config) {
        Ok(client) => client,
        Err(error) => {
            tracing::warn!(bridge = %bridge.id, %error, "could not create Hue client");
            return;
        }
    };
    loop {
        match hue::observe(&client, &bridge).await {
            Ok(observation) => {
                health.write().await.insert(bridge.id.clone(), true);
                ingest(&state, &observation).await;
                if let Err(error) =
                    stream_updates(&state, &bridge, &client, config.poll_seconds).await
                {
                    tracing::warn!(bridge = %bridge.id, %error, "Hue event stream disconnected");
                }
            }
            Err(error) => tracing::warn!(bridge = %bridge.id, %error, "Hue resource poll failed"),
        }
        health.write().await.insert(bridge.id.clone(), false);
        mark_unavailable(&state, &bridge.id).await;
        tokio::time::sleep(Duration::from_secs(config.reconnect_seconds)).await;
    }
}

async fn stream_updates(
    state: &AppState,
    bridge: &HueBridgeConfig,
    client: &HueClient,
    poll_seconds: u64,
) -> anyhow::Result<()> {
    let response = client.events().await?;
    let mut stream = response.bytes_stream();
    let mut buffer = EventBuffer::default();
    let mut poll = tokio::time::interval(Duration::from_secs(poll_seconds));
    poll.tick().await;
    loop {
        tokio::select! {
            chunk = stream.next() => {
                let chunk = chunk.ok_or_else(|| anyhow::anyhow!("Hue closed its event stream"))??;
                if buffer.push(&chunk) { refresh(state, bridge, client).await?; }
            }
            _ = poll.tick() => refresh(state, bridge, client).await?,
        }
    }
}

async fn refresh(
    state: &AppState,
    bridge: &HueBridgeConfig,
    client: &HueClient,
) -> anyhow::Result<()> {
    let observation = hue::observe(client, bridge).await?;
    ingest(state, &observation).await;
    Ok(())
}

async fn ingest(state: &AppState, observation: &hue::Observation) {
    for batch in &observation.batches {
        ingest_observations_with_metadata(
            state,
            &batch.address,
            &batch.name,
            "hue",
            None,
            batch.manufacturer.clone(),
            batch.model.clone(),
            batch.observations.clone(),
        )
        .await;
    }
}

#[derive(Default)]
struct EventBuffer {
    bytes: Vec<u8>,
}

impl EventBuffer {
    fn push(&mut self, chunk: &[u8]) -> bool {
        self.bytes.extend_from_slice(chunk);
        let mut received = false;
        while let Some(end) = self.bytes.windows(2).position(|window| window == b"\n\n") {
            let event = self.bytes.drain(..end + 2).collect::<Vec<_>>();
            received |= event
                .split(|byte| *byte == b'\n')
                .any(|line| line.starts_with(b"data:"));
        }
        if self.bytes.len() > 1_048_576 {
            self.bytes.clear();
        }
        received
    }
}

async fn mark_unavailable(state: &AppState, id: &str) {
    let addresses = state
        .discoveries
        .read()
        .await
        .iter()
        .filter(|discovery| {
            discovery.protocol == "hue"
                && hue::parse_address(&discovery.address).is_ok_and(|(bridge, _)| bridge == id)
        })
        .map(|discovery| discovery.address.clone())
        .collect::<Vec<_>>();
    for address in addresses {
        ingest_availability(state, &address, false, "hue").await;
    }
}

async fn reconcile(state: &AppState, config: &HueConfig) {
    let configured = config
        .bridges
        .iter()
        .map(|bridge| bridge.id.clone())
        .collect::<HashSet<_>>();
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "hue"
            || hue::parse_address(&discovery.address).is_ok_and(|(id, _)| configured.contains(id))
    });
}

async fn publish_status(state: &AppState, config: &HueConfig, health: &Health) {
    let status = if !config.enabled {
        "disabled"
    } else if config.bridges.is_empty() {
        "unconfigured"
    } else {
        let connected = health
            .read()
            .await
            .values()
            .filter(|connected| **connected)
            .count();
        if connected == config.bridges.len() {
            "connected"
        } else if connected == 0 {
            "error"
        } else {
            "degraded"
        }
    };
    *state.hue_status.write().await = status.into();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_buffer_handles_fragmented_sse_frames() {
        let mut buffer = EventBuffer::default();
        assert!(!buffer.push(b"id: 1\nda"));
        assert!(buffer.push(b"ta: [{\"type\":\"update\"}]\n\n"));
        assert!(buffer.bytes.is_empty());
    }
}
