use std::time::{Duration, Instant};

use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_home_observations_with_metadata},
    integrations::gdacs,
};

const ADDRESS: &str = "gdacs:current-alerts";
const PROTOCOL: &str = "gdacs";

pub(crate) async fn gdacs_adapter(state: AppState) {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!(
            "Haven/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/imlunahey/home-automation)"
        ))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create GDACS client");
            *state.gdacs_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().gdacs.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &client, &config.minimum_alert_level).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, client: &reqwest::Client, minimum_alert_level: &str) {
    match gdacs::fetch(client, minimum_alert_level).await {
        Ok(observations) => {
            ingest_home_observations_with_metadata(
                state,
                ADDRESS,
                "Global disaster alerts",
                PROTOCOL,
                None,
                Some("Global Disaster Alert and Coordination System, GDACS".into()),
                Some("Current multi-hazard alerts".into()),
                observations,
            )
            .await;
            *state.gdacs_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "GDACS alert update failed; retaining the last sample");
            ingest_availability(state, ADDRESS, false, PROTOCOL).await;
            *state.gdacs_status.write().await = "error".into();
        }
    }
}

async fn disable(state: &AppState, config_changed: bool) {
    *state.gdacs_status.write().await = "disabled".into();
    if config_changed {
        state
            .discoveries
            .write()
            .await
            .retain(|device| device.protocol != PROTOCOL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_alerts_have_one_stable_native_identity() {
        assert_eq!(ADDRESS, "gdacs:current-alerts");
        assert_eq!(PROTOCOL, "gdacs");
    }
}
