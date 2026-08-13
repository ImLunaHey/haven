use std::time::{Duration, Instant};

use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_home_observations_with_metadata},
    integrations::usgs_earthquakes,
};

const ADDRESS: &str = "usgs-earthquakes:past-day";
const PROTOCOL: &str = "usgs_earthquakes";

pub(crate) async fn usgs_earthquakes_adapter(state: AppState) {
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
            tracing::error!(%error, "could not create USGS earthquake client");
            *state.usgs_earthquakes_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().usgs_earthquakes.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            poll(&state, &client).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, client: &reqwest::Client) {
    match usgs_earthquakes::fetch(client).await {
        Ok(observations) => {
            ingest_home_observations_with_metadata(
                state,
                ADDRESS,
                "Earthquakes · Past day",
                PROTOCOL,
                None,
                Some("USGS".into()),
                Some("Earthquake GeoJSON feed".into()),
                observations,
            )
            .await;
            *state.usgs_earthquakes_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, "USGS earthquake feed update failed; retaining the last sample");
            ingest_availability(state, ADDRESS, false, PROTOCOL).await;
            *state.usgs_earthquakes_status.write().await = "error".into();
        }
    }
}

async fn disable(state: &AppState, config_changed: bool) {
    *state.usgs_earthquakes_status.write().await = "disabled".into();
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
    fn public_feed_has_one_stable_native_identity() {
        assert_eq!(ADDRESS, "usgs-earthquakes:past-day");
        assert_eq!(PROTOCOL, "usgs_earthquakes");
    }
}
