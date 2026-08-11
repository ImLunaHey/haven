mod discovery;
mod reconcile;

use crate::{
    AppState, config::SonosConfig, integrations::sonos, upnp_event_runtime::SubscriptionManager,
};
use std::{collections::HashSet, time::Instant};
use tokio::time::Duration;

pub(crate) async fn sonos_adapter(state: AppState) {
    let mut previous = None::<SonosConfig>;
    let mut last_scan = None::<Instant>;
    let mut last_poll = None::<Instant>;
    let mut known = HashSet::<String>::new();
    let mut subscriptions = SubscriptionManager::default();
    let mut events = state.upnp.subscribe_events();
    loop {
        let (config, server_bind) = {
            let config = state.config.load();
            (config.sonos.clone(), config.server.bind.clone())
        };
        let changed = previous.as_ref() != Some(&config);
        if !config.enabled {
            if previous.as_ref().is_some_and(|previous| previous.enabled) {
                mark_all_unavailable(&state, &known).await;
                clear_discoveries(&state).await;
                subscriptions.clear(&state.upnp).await;
                state.sonos.set_subscription_count(0);
                state.sonos.clear().await;
                known.clear();
            }
            state.sonos.set_status("disabled").await;
            previous = Some(config);
            last_scan = None;
            last_poll = None;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        if changed || due(last_scan, config.scan_seconds) {
            last_scan = Some(Instant::now());
            scan_and_refresh(&state, &config, &mut known).await;
            last_poll = Some(Instant::now());
        } else if due(last_poll, config.poll_seconds) {
            last_poll = Some(Instant::now());
            refresh_inventory(&state, &config, &known).await;
        }
        let event_config = event_config(&config);
        subscriptions
            .maintain(
                &state.upnp,
                &event_config,
                &server_bind,
                &state.sonos.devices().await,
                |device| sonos::address(&device.udn),
            )
            .await;
        state
            .sonos
            .set_subscription_count(subscriptions.active_count());
        previous = Some(config);
        tokio::select! {
            event = events.recv() => handle_event(&state, &mut events, event).await,
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
}

fn event_config(config: &SonosConfig) -> crate::config::UpnpConfig {
    crate::config::UpnpConfig {
        enabled: true,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

async fn handle_event(
    state: &AppState,
    events: &mut tokio::sync::broadcast::Receiver<String>,
    event: Result<String, tokio::sync::broadcast::error::RecvError>,
) {
    match event {
        Ok(address) if address.starts_with("sonos:") => {
            tokio::time::sleep(Duration::from_millis(100)).await;
            while events.try_recv().is_ok() {}
            refresh_now(state).await;
        }
        Ok(_) => {}
        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
            tracing::debug!(skipped, "Sonos event callbacks were coalesced");
            refresh_now(state).await;
        }
        Err(tokio::sync::broadcast::error::RecvError::Closed) => {}
    }
}

pub(crate) async fn refresh_now(state: &AppState) {
    let config = state.config.load().sonos.clone();
    if config.enabled {
        let devices = state.sonos.devices().await;
        apply_refresh(state, &config, devices).await;
    }
}

async fn scan_and_refresh(state: &AppState, config: &SonosConfig, known: &mut HashSet<String>) {
    match discovery::scan(config).await {
        Ok(devices) => {
            let seen = addresses(&devices);
            reconcile::mark_missing(state, known, &seen).await;
            clear_missing_discoveries(state, &seen).await;
            *known = seen;
            apply_refresh(state, config, devices).await;
        }
        Err(error) => {
            tracing::warn!(%error, "Sonos discovery scan failed");
            state.sonos.set_status("error").await;
        }
    }
}

async fn refresh_inventory(state: &AppState, config: &SonosConfig, known: &HashSet<String>) {
    let devices = state.sonos.devices().await;
    if devices.is_empty() {
        state.sonos.set_status("empty").await;
        return;
    }
    apply_refresh(state, config, devices).await;
    for address in known {
        if state.sonos.device(address).await.is_none() {
            crate::integration_ingest::ingest_availability(state, address, false, "sonos").await;
        }
    }
}

async fn apply_refresh(
    state: &AppState,
    config: &SonosConfig,
    devices: Vec<crate::integrations::upnp::UpnpDevice>,
) {
    if devices.is_empty() {
        state.sonos.clear().await;
        state.sonos.set_status("empty").await;
        return;
    }
    match reconcile::refresh(state, config, &devices).await {
        Ok(refresh) => {
            let status = if refresh.healthy.len() == devices.len() {
                "connected"
            } else if refresh.healthy.is_empty() {
                "error"
            } else {
                "degraded"
            };
            let indexed = devices
                .into_iter()
                .filter_map(|device| sonos::address(&device.udn).map(|address| (address, device)))
                .collect();
            let changed = state
                .sonos
                .replace(indexed, refresh.topology, refresh.alarms, refresh.favorites)
                .await;
            if changed {
                let _ = state.tx.send(crate::domain::RealtimeEvent::MediaChanged);
            }
            state.sonos.set_status(status).await;
        }
        Err(error) => {
            tracing::warn!(%error, "Sonos topology refresh failed");
            state.sonos.set_status("error").await;
        }
    }
}

fn addresses(devices: &[crate::integrations::upnp::UpnpDevice]) -> HashSet<String> {
    devices
        .iter()
        .filter_map(|device| sonos::address(&device.udn))
        .collect()
}

fn due(last: Option<Instant>, seconds: u64) -> bool {
    last.is_none_or(|instant| instant.elapsed() >= Duration::from_secs(seconds))
}

async fn mark_all_unavailable(state: &AppState, known: &HashSet<String>) {
    for address in known {
        crate::integration_ingest::ingest_availability(state, address, false, "sonos").await;
    }
}

async fn clear_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "sonos");
}

async fn clear_missing_discoveries(state: &AppState, seen: &HashSet<String>) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "sonos" || seen.contains(&device.address));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_immediately_and_honours_hot_reloadable_intervals() {
        assert!(due(None, 60));
        assert!(!due(Some(Instant::now()), 60));
    }

    #[test]
    fn event_subscriptions_share_the_hardened_upnp_client_bounds() {
        let config = SonosConfig {
            enabled: true,
            scan_seconds: 600,
            search_seconds: 4,
            poll_seconds: 30,
            timeout_seconds: 9,
        };

        let event = event_config(&config);

        assert!(event.enabled);
        assert_eq!(event.scan_seconds, 600);
        assert_eq!(event.search_seconds, 4);
        assert_eq!(event.timeout_seconds, 9);
    }
}
