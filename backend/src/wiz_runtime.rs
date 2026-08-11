use crate::{
    AppState,
    config::WizConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::wiz,
};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;

pub(crate) async fn wiz_adapter(state: AppState) {
    let mut previous = None;
    let mut addresses = HashMap::<String, String>::new();
    let mut last_poll = None;
    loop {
        let config = state.config.load().wiz.clone();
        if previous.as_ref() != Some(&config) {
            reconcile(&state, &config, &mut addresses).await;
            previous = Some(config.clone());
            last_poll = None;
        }
        if !config.enabled {
            *state.wiz_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.wiz_status.write().await = "unconfigured".into();
        } else if last_poll
            .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_all(&state, &config, &mut addresses).await;
            *state.wiz_status.write().await = poll_status(failures, config.devices.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll_all(
    state: &AppState,
    config: &WizConfig,
    addresses: &mut HashMap<String, String>,
) -> usize {
    let mut failures = 0;
    for device in &config.devices {
        let result = match wiz::client(device, config) {
            Ok(client) => wiz::observe(&client, device).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(observation) => {
                ingest_observations_with_metadata(
                    state,
                    &observation.batch.address,
                    &observation.batch.name,
                    "wiz",
                    None,
                    Some("WiZ".into()),
                    observation.model,
                    observation.batch.observations,
                )
                .await;
                addresses.insert(device.id.clone(), observation.batch.address);
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(device = %device.id, %error, "WiZ poll failed");
                if let Some(address) = addresses.get(&device.id) {
                    ingest_availability(state, address, false, "wiz").await;
                }
            }
        }
    }
    failures
}

async fn reconcile(state: &AppState, config: &WizConfig, addresses: &mut HashMap<String, String>) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    addresses.retain(|id, _| configured.contains(id));
    state.discoveries.write().await.retain(|discovery| {
        discovery.protocol != "wiz"
            || wiz::parse_address(&discovery.address).is_ok_and(|id| configured.contains(id))
    });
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
    fn status_distinguishes_partial_outages() {
        assert_eq!(poll_status(0, 2), "connected");
        assert_eq!(poll_status(1, 2), "degraded");
        assert_eq!(poll_status(2, 2), "error");
    }
}
