use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::upnp,
};
use std::{collections::HashSet, time::Duration};

pub(crate) async fn upnp_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previous_enabled = false;
    loop {
        let config = state.config.load().upnp.clone();
        if !config.enabled {
            if previous_enabled {
                clear_discoveries(&state).await;
                state.upnp_devices.write().await.clear();
                known.clear();
            }
            *state.upnp_status.write().await = "disabled".into();
            previous_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previous_enabled = true;
        match scan(&state, &config, &mut known).await {
            Ok(count) => {
                *state.upnp_status.write().await =
                    if count == 0 { "empty" } else { "connected" }.into();
            }
            Err(error) => {
                tracing::warn!(%error, "UPnP discovery scan failed");
                *state.upnp_status.write().await = "error".into();
            }
        }
        sleep_until_change(&state, &config, Duration::from_secs(config.scan_seconds)).await;
    }
}

async fn scan(
    state: &AppState,
    config: &crate::config::UpnpConfig,
    known: &mut HashSet<String>,
) -> anyhow::Result<usize> {
    let devices = upnp::discover(config).await?;
    let client = upnp::client(config)?;
    let seen = devices
        .iter()
        .map(|device| upnp::address(&device.udn))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "upnp").await;
    }
    for device in &devices {
        let observations = upnp::observe(&client, device).await;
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
    *state.upnp_devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (upnp::address(&device.udn), device))
        .collect();
    *known = seen;
    Ok(devices.len())
}

async fn clear_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "upnp");
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::UpnpConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().upnp != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn upnp_protocol_identity_is_stable() {
        assert_eq!(
            crate::integrations::upnp::address("uuid:router"),
            "upnp:router"
        );
    }
}
