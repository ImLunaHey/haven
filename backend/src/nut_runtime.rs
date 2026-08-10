use crate::{
    AppState, config::NutConfig, integration_ingest::ingest_observations_with_metadata,
    integrations::nut,
};
use std::{collections::HashSet, time::Instant};
use tokio::time::Duration;

pub(crate) async fn nut_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().nut.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_discoveries(&state, &config).await;
        }
        if !config.enabled {
            *state.nut_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.nut_status.write().await = "unconfigured".into();
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_devices(&state, &config).await;
            *state.nut_status.write().await = poll_status(failures, config.devices.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn reconcile_discoveries(state: &AppState, config: &NutConfig) {
    let addresses = config
        .devices
        .iter()
        .map(|device| nut::address(&device.id))
        .collect::<HashSet<_>>();
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "nut" || addresses.contains(&device.address));
}

async fn poll_devices(state: &AppState, config: &NutConfig) -> usize {
    let mut failures = 0;
    for device in &config.devices {
        match nut::poll(device, config.timeout_seconds).await {
            Ok(snapshot) => {
                ingest_observations_with_metadata(
                    state,
                    &nut::address(&device.id),
                    &device.name,
                    "nut",
                    None,
                    snapshot.manufacturer,
                    snapshot.model,
                    snapshot.observations,
                )
                .await;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.id, %error, "NUT UPS poll failed");
            }
        }
    }
    failures
}

fn poll_status(failures: usize, total: usize) -> &'static str {
    match failures {
        0 => "connected",
        count if count == total => "error",
        _ => "degraded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_status_distinguishes_partial_and_total_failure() {
        assert_eq!(poll_status(0, 2), "connected");
        assert_eq!(poll_status(1, 2), "degraded");
        assert_eq!(poll_status(2, 2), "error");
    }
}
