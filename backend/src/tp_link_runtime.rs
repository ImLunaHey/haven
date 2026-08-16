use std::time::{Duration, Instant};

mod addressing;

use chrono::Utc;

use crate::{
    AppState,
    config::TpLinkConfig,
    domain::{CapabilityKind, CapabilityValue},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::{self, ObservedCapability, tp_link},
    record_discovery,
};

const PROTOCOL: &str = "tp_link";

pub(crate) async fn tp_link_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    let mut last_scan: Option<Instant> = None;
    loop {
        let config = state.config.load().tp_link.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            *state.tp_link_status.write().await = "disabled".into();
            if changed {
                clear_discovery(&state).await;
            }
        } else {
            if changed {
                clear_discovery(&state).await;
            }
            if config.discovery_enabled
                && last_scan
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.scan_seconds))
            {
                last_scan = Some(Instant::now());
                if let Err(error) = scan(&state, &config).await {
                    tracing::warn!(%error, "TP-Link local discovery failed");
                }
            }
            let current = state.config.load().tp_link.clone();
            if changed
                || last_poll
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(current.poll_seconds))
            {
                last_poll = Some(Instant::now());
                poll(&state, &current).await;
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn scan(state: &AppState, config: &TpLinkConfig) -> Result<(), tp_link::TpLinkError> {
    let candidates = tp_link::discover(config.search_seconds).await?;
    for candidate in &candidates {
        record_discovery(
            state,
            integrations::DiscoveredDevice {
                address: tp_link::device_address(&candidate.id),
                name: candidate.name.clone(),
                protocol: PROTOCOL.into(),
                manufacturer: Some(
                    if candidate.protocol == "legacy" {
                        "TP-Link Kasa"
                    } else {
                        "TP-Link Tapo/Kasa"
                    }
                    .into(),
                ),
                model: candidate.model.clone(),
                last_seen: Utc::now(),
                rssi: None,
                observations: vec![ObservedCapability {
                    name: Some("Local connectivity".into()),
                    kind: CapabilityKind::Connectivity,
                    value: CapabilityValue::Boolean(true),
                    unit: None,
                    writable: false,
                    options: vec![],
                }],
                scope: integrations::DiscoveryScope::Room,
                provider: None,
            },
        )
        .await;
    }
    addressing::reconcile_candidates(state, config, &candidates).await;
    Ok(())
}

async fn poll(state: &AppState, config: &TpLinkConfig) {
    let mut connected = 0_usize;
    let mut learned = Vec::new();
    for device in &config.devices {
        let address = tp_link::device_address(&device.id);
        match tp_link::poll(device, config.timeout_seconds).await {
            Ok(snapshot) => {
                connected += 1;
                if let Some(update) = addressing::learned_update(device, &snapshot) {
                    learned.push(update);
                }
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &snapshot.name,
                    PROTOCOL,
                    None,
                    Some(snapshot.manufacturer.clone()),
                    snapshot.model.clone(),
                    tp_link::observations(&snapshot),
                )
                .await;
            }
            Err(error) => {
                tracing::warn!(%error, device_id = %device.id, protocol = %device.protocol, "TP-Link device update failed; retaining the last sample");
                ingest_availability(state, &address, false, PROTOCOL).await;
            }
        }
    }
    addressing::persist_updates(state, &learned).await;
    *state.tp_link_status.write().await = if config.devices.is_empty() {
        "unconfigured"
    } else if connected == config.devices.len() {
        "connected"
    } else if connected > 0 {
        "degraded"
    } else {
        "error"
    }
    .into();
}

async fn clear_discovery(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != PROTOCOL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_stable_across_dhcp_changes() {
        assert_eq!(tp_link::device_address("desk-plug"), "tp_link:desk-plug");
        assert_eq!(PROTOCOL, "tp_link");
    }
}
