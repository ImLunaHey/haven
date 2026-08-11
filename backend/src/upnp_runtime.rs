use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::upnp,
    upnp_event_runtime::SubscriptionManager,
};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

pub(crate) async fn upnp_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previous = None;
    let mut previous_sonos_enabled = None;
    let mut last_scan = None;
    let mut subscriptions = SubscriptionManager::default();
    let mut events = state.upnp.subscribe_events();
    loop {
        let (config, server_bind, sonos_enabled) = {
            let config = state.config.load();
            (
                config.upnp.clone(),
                config.server.bind.clone(),
                config.sonos.enabled,
            )
        };
        let changed =
            previous.as_ref() != Some(&config) || previous_sonos_enabled != Some(sonos_enabled);
        if !config.enabled {
            if previous.as_ref().is_some_and(|config| config.enabled) {
                subscriptions.clear(&state.upnp).await;
                state.upnp.set_subscription_count(0);
                clear_discoveries(&state).await;
                state.upnp.clear_devices().await;
                known.clear();
            }
            state.upnp.set_status("disabled").await;
            previous = Some(config);
            previous_sonos_enabled = Some(sonos_enabled);
            last_scan = None;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        if changed || scan_due(last_scan, config.scan_seconds) {
            match scan(&state, &config, sonos_enabled, &mut known).await {
                Ok(count) => {
                    state
                        .upnp
                        .set_status(if count == 0 { "empty" } else { "connected" })
                        .await;
                }
                Err(error) => {
                    tracing::warn!(%error, "UPnP discovery scan failed");
                    state.upnp.set_status("error").await;
                }
            }
            last_scan = Some(Instant::now());
            previous = Some(config.clone());
            previous_sonos_enabled = Some(sonos_enabled);
        }
        subscriptions
            .maintain(
                &state.upnp,
                &config,
                &server_bind,
                &state.upnp.devices().await,
                |device| Some(upnp::address(&device.udn)),
            )
            .await;
        state
            .upnp
            .set_subscription_count(subscriptions.active_count());
        tokio::select! {
            event = events.recv() => {
                match event {
                    Ok(address) => refresh_from_event(&state, &config, &address).await,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::debug!(skipped, "UPnP event callbacks were coalesced");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
                }
            }
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
}

fn scan_due(last_scan: Option<Instant>, scan_seconds: u64) -> bool {
    last_scan.is_none_or(|scan| scan.elapsed() >= Duration::from_secs(scan_seconds))
}

async fn scan(
    state: &AppState,
    config: &crate::config::UpnpConfig,
    sonos_enabled: bool,
    known: &mut HashSet<String>,
) -> anyhow::Result<usize> {
    let mut devices = upnp::discover(config).await?;
    if sonos_enabled {
        devices.retain(|device| !crate::integrations::sonos::is_sonos(device));
    }
    let client = upnp::client(config)?;
    let seen = devices
        .iter()
        .map(|device| upnp::address(&device.udn))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "upnp").await;
    }
    clear_missing_discoveries(state, &seen).await;
    for device in &devices {
        ingest_device(state, &client, device).await;
    }
    state
        .upnp
        .replace_devices(
            devices
                .iter()
                .cloned()
                .map(|device| (upnp::address(&device.udn), device))
                .collect::<HashMap<_, _>>(),
        )
        .await;
    if devices
        .iter()
        .any(|device| device.connection_service().is_some())
    {
        let _ = state.tx.send(crate::domain::RealtimeEvent::NetworkChanged);
    }
    *known = seen;
    Ok(devices.len())
}

async fn refresh_from_event(state: &AppState, config: &crate::config::UpnpConfig, address: &str) {
    let Some(device) = state.upnp.device(address).await else {
        return;
    };
    let client = match upnp::client(config) {
        Ok(client) => client,
        Err(error) => {
            tracing::debug!(%error, "could not refresh UPnP event state");
            return;
        }
    };
    ingest_device(state, &client, &device).await;
    if device.connection_service().is_some() {
        let _ = state.tx.send(crate::domain::RealtimeEvent::NetworkChanged);
    }
}

async fn ingest_device(state: &AppState, client: &reqwest::Client, device: &upnp::UpnpDevice) {
    let observations = upnp::observe(client, device).await;
    ingest_observations_with_metadata(
        state,
        &upnp::address(&device.udn),
        &device.name,
        "upnp",
        None,
        device.manufacturer.clone(),
        device.model.clone(),
        observations,
    )
    .await;
}

async fn clear_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "upnp");
}

async fn clear_missing_discoveries(state: &AppState, seen: &HashSet<String>) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "upnp" || seen.contains(&device.address));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upnp_protocol_identity_is_stable() {
        assert_eq!(
            crate::integrations::upnp::address("uuid:router"),
            "upnp:router"
        );
    }

    #[test]
    fn scans_immediately_then_honours_the_hot_reloadable_interval() {
        assert!(scan_due(None, 300));
        assert!(!scan_due(Some(Instant::now()), 300));
    }
}
