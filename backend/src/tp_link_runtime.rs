use std::time::{Duration, Instant};

use crate::{
    AppState,
    config::TpLinkConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::tp_link,
};

const PROTOCOL: &str = "tp_link";

pub(crate) async fn tp_link_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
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
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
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
