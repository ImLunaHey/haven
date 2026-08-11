use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::roku,
};
use std::{collections::HashSet, time::Duration};

pub(crate) async fn roku_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previously_enabled = false;
    loop {
        let config = state.config.load().roku.clone();
        if !config.enabled {
            if previously_enabled {
                clear(&state).await;
                known.clear();
            }
            *state.roku_status.write().await = "disabled".into();
            previously_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previously_enabled = true;
        match scan(&state, &config, &mut known).await {
            Ok((found, online)) => {
                *state.roku_status.write().await = match (found, online) {
                    (0, _) => "empty",
                    (found, online) if found == online => "connected",
                    (_, 0) => "error",
                    _ => "degraded",
                }
                .into();
            }
            Err(error) => {
                tracing::warn!(%error, "Roku discovery failed");
                *state.roku_status.write().await = "error".into();
            }
        }
        sleep_until_change(&state, &config, Duration::from_secs(config.scan_seconds)).await;
    }
}

async fn scan(
    state: &AppState,
    config: &crate::config::RokuConfig,
    known: &mut HashSet<String>,
) -> anyhow::Result<(usize, usize)> {
    let devices = roku::discover(config.search_seconds).await?;
    let seen = devices
        .iter()
        .map(|device| roku::address(&device.id))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "roku").await;
    }
    let mut online = 0;
    for device in &devices {
        let address = roku::address(&device.id);
        match roku::observe(config, device).await {
            Ok((snapshot, observations)) if identity_matches(&device.id, &snapshot.device_id) => {
                online += 1;
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &snapshot.name,
                    "roku",
                    None,
                    Some(snapshot.manufacturer),
                    snapshot.model,
                    observations,
                )
                .await;
            }
            Ok((snapshot, _)) => {
                tracing::warn!(discovered = %device.id, reported = %snapshot.device_id, "Roku identity changed during discovery");
                ingest_availability(state, &address, false, "roku").await;
            }
            Err(error) => {
                tracing::debug!(%error, roku = %device.id, "Roku status unavailable");
                ingest_availability(state, &address, false, "roku").await;
            }
        }
    }
    *state.roku_devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (roku::address(&device.id), device))
        .collect();
    *known = seen;
    Ok((devices.len(), online))
}

fn identity_matches(discovered: &str, reported: &str) -> bool {
    reported.is_empty() || discovered.eq_ignore_ascii_case(reported)
}

async fn clear(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "roku");
    state.roku_devices.write().await.clear();
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::RokuConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().roku != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_allows_older_empty_device_ids_but_rejects_changes() {
        assert!(identity_matches("roku-1", ""));
        assert!(identity_matches("ROKU-1", "roku-1"));
        assert!(!identity_matches("roku-1", "roku-2"));
    }
}
