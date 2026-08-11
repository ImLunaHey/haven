use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::google_cast,
};
use std::{collections::HashSet, time::Duration};

pub(crate) async fn google_cast_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previous_enabled = false;
    loop {
        let config = state.config.load().google_cast.clone();
        if !config.enabled {
            if previous_enabled {
                clear(&state).await;
                known.clear();
            }
            *state.google_cast_status.write().await = "disabled".into();
            previous_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previous_enabled = true;
        match scan(&state, config.search_seconds, &mut known).await {
            Ok((discovered, online)) => {
                *state.google_cast_status.write().await = match (discovered, online) {
                    (0, _) => "empty",
                    (_, 0) => "degraded",
                    _ => "connected",
                }
                .into();
            }
            Err(error) => {
                tracing::warn!(%error, "Google Cast discovery scan failed");
                *state.google_cast_status.write().await = "error".into();
            }
        }
        sleep_until_change(&state, &config, Duration::from_secs(config.scan_seconds)).await;
    }
}

async fn scan(
    state: &AppState,
    search_seconds: u64,
    known: &mut HashSet<String>,
) -> anyhow::Result<(usize, usize)> {
    let devices = google_cast::discover(search_seconds).await?;
    let seen = devices
        .iter()
        .map(|device| google_cast::address(&device.id))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "google_cast").await;
    }
    let mut online = 0;
    for device in &devices {
        let address = google_cast::address(&device.id);
        match google_cast::observe(device).await {
            Ok(observations) => {
                online += 1;
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &device.name,
                    "google_cast",
                    None,
                    Some("Google".into()),
                    device.model.clone(),
                    observations,
                )
                .await;
            }
            Err(error) => {
                tracing::debug!(%error, device = %device.name, "Google Cast status unavailable");
                ingest_availability(state, &address, false, "google_cast").await;
            }
        }
    }
    *state.google_cast_devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (google_cast::address(&device.id), device))
        .collect();
    *known = seen;
    Ok((devices.len(), online))
}

async fn clear(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "google_cast");
    state.google_cast_devices.write().await.clear();
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::GoogleCastConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().google_cast != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_uses_the_protocol_identity_owned_by_the_adapter() {
        assert_eq!(google_cast::address("LivingRoom"), "cast:livingroom");
    }
}
