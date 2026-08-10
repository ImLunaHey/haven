use crate::{
    AppState, config::RestConfig, integration_ingest::ingest_observations_with_metadata,
    integrations::rest,
};
use std::{collections::HashSet, time::Instant};
use tokio::time::Duration;

pub(crate) async fn rest_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().rest.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_discoveries(&state, &config).await;
        }
        if !config.enabled {
            *state.rest_status.write().await = "disabled".into();
        } else if config.resources.is_empty() {
            *state.rest_status.write().await = "unconfigured".into();
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_resources(&state, &config).await;
            *state.rest_status.write().await = poll_status(failures, config.resources.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn reconcile_discoveries(state: &AppState, config: &RestConfig) {
    let addresses = config
        .resources
        .iter()
        .map(|resource| rest::address(&resource.id))
        .collect::<HashSet<_>>();
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "rest" || addresses.contains(&device.address));
}

async fn poll_resources(state: &AppState, config: &RestConfig) -> usize {
    let mut failures = 0;
    for resource in &config.resources {
        match rest::poll(resource, config.timeout_seconds).await {
            Ok(observations) => {
                ingest_observations_with_metadata(
                    state,
                    &rest::address(&resource.id),
                    &resource.name,
                    "rest",
                    None,
                    Some("REST".into()),
                    Some("JSON resource".into()),
                    observations,
                )
                .await;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(resource = %resource.id, %error, "REST resource poll failed");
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
