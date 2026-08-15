use std::time::{Duration, Instant};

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
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            if changed {
                clear_discovery(&state).await;
            }
            last_poll = Some(Instant::now());
            poll(&state, &config).await;
        }
        if config.enabled
            && config.discovery_enabled
            && last_scan
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.scan_seconds))
        {
            last_scan = Some(Instant::now());
            if let Err(error) = scan(&state, &config).await {
                tracing::warn!(%error, "TP-Link local discovery failed");
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn scan(state: &AppState, config: &TpLinkConfig) -> Result<(), tp_link::TpLinkError> {
    for (host, response) in tp_link::discover_legacy(config.search_seconds).await? {
        let Some(candidate) = tp_link::legacy_candidate(&host.to_string(), &response) else {
            continue;
        };
        record_discovery(
            state,
            integrations::DiscoveredDevice {
                address: tp_link::device_address(&candidate.id),
                name: candidate.name,
                protocol: PROTOCOL.into(),
                manufacturer: Some("TP-Link Kasa".into()),
                model: candidate.model,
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
            },
        )
        .await;
    }
    Ok(())
}

async fn poll(state: &AppState, config: &TpLinkConfig) {
    let mut connected = 0_usize;
    for device in &config.devices {
        let address = tp_link::device_address(&device.id);
        match tp_link::poll(device, config.timeout_seconds).await {
            Ok(snapshot) => {
                connected += 1;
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
