mod camera;
mod capabilities;
mod controls;
mod discovery;
mod events;
mod media;

pub(crate) use controls::apply as apply_control;

use crate::{
    AppState, config::OnvifConfig, domain::RealtimeEvent, integration_ingest::ingest_availability,
    integrations::onvif,
};
use std::{collections::HashMap, sync::Arc, time::Instant};
use tokio::{sync::RwLock, task::JoinHandle, time::Duration};

type Health = Arc<RwLock<HashMap<String, bool>>>;

pub(crate) async fn onvif_adapter(state: AppState) {
    let mut previous = None::<OnvifConfig>;
    let mut workers = Vec::<JoinHandle<()>>::new();
    let health = Health::default();
    let mut last_scan = None::<Instant>;
    loop {
        let config = state.config.load().onvif.clone();
        if previous.as_ref() != Some(&config) {
            for worker in workers.drain(..) {
                worker.abort();
            }
            if let Some(previous) = previous.as_ref() {
                mark_removed_unavailable(&state, previous, &config).await;
            }
            health.write().await.clear();
            if state.onvif.clear().await {
                let _ = state.tx.send(RealtimeEvent::CamerasChanged);
            }
            reconcile_discoveries(&state).await;
            spawn_workers(&state, &config, &health, &mut workers).await;
            previous = Some(config.clone());
            last_scan = None;
        }
        if config.enabled
            && config.discovery_enabled
            && last_scan
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.scan_seconds))
        {
            last_scan = Some(Instant::now());
            if let Err(error) = discovery::scan(&state, config.search_seconds).await {
                tracing::warn!(%error, "ONVIF WS-Discovery scan failed");
            }
        }
        publish_status(&state, &config, &health).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn spawn_workers(
    state: &AppState,
    config: &OnvifConfig,
    health: &Health,
    workers: &mut Vec<JoinHandle<()>>,
) {
    if !config.enabled {
        return;
    }
    for target in &config.cameras {
        health.write().await.insert(target.id.clone(), false);
        let id = onvif::address(&target.id);
        let poll_state = state.clone();
        let poll_config = config.clone();
        let poll_target = target.clone();
        let poll_health = health.clone();
        workers.push(tokio::spawn(async move {
            supervise_camera(poll_state, poll_config, poll_target, poll_health).await;
        }));
        if target.events_enabled {
            let event_state = state.clone();
            let event_config = config.clone();
            workers.push(tokio::spawn(async move {
                events::supervise(event_state, event_config, id).await;
            }));
        }
    }
}

async fn supervise_camera(
    state: AppState,
    config: OnvifConfig,
    target: crate::config::OnvifCameraConfig,
    health: Health,
) {
    let id = onvif::address(&target.id);
    loop {
        match camera::inspect(&config, &target).await {
            Ok(runtime) => {
                if state.onvif.upsert(runtime).await {
                    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
                }
                if let Some(runtime) = state.onvif.camera(&id).await {
                    camera::ingest(&state, &runtime).await;
                }
                health.write().await.insert(target.id.clone(), true);
            }
            Err(error) => {
                tracing::warn!(camera = %target.id, %error, "ONVIF camera poll failed");
                health.write().await.insert(target.id.clone(), false);
                camera::mark_offline(&state, &id, &id).await;
            }
        }
        tokio::time::sleep(Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn mark_removed_unavailable(state: &AppState, previous: &OnvifConfig, next: &OnvifConfig) {
    for target in &previous.cameras {
        if !next.enabled
            || !next
                .cameras
                .iter()
                .any(|candidate| candidate.id == target.id)
        {
            ingest_availability(state, &onvif::address(&target.id), false, "onvif").await;
        }
    }
}

async fn reconcile_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "onvif");
}

async fn publish_status(state: &AppState, config: &OnvifConfig, health: &Health) {
    let status = if !config.enabled {
        "disabled"
    } else if config.cameras.is_empty() {
        if config.discovery_enabled {
            "empty"
        } else {
            "unconfigured"
        }
    } else {
        let connected = health.read().await.values().filter(|value| **value).count();
        if connected == config.cameras.len() {
            "connected"
        } else if connected == 0 {
            "error"
        } else {
            "degraded"
        }
    };
    state.onvif.set_status(status).await;
}

#[cfg(test)]
mod tests {
    #[test]
    fn configured_addresses_match_ws_discovery_identity() {
        assert_eq!(
            crate::integrations::onvif::address("urn:uuid:CAMERA"),
            crate::integrations::onvif::address("CAMERA")
        );
    }
}
