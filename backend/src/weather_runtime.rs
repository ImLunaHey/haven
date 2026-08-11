use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityValue, RealtimeEvent},
    integration_ingest::ingest_observations_with_metadata,
    integrations::{self, ObservedCapability},
};
use std::time::{Duration, Instant};

pub(crate) async fn weather_adapter(state: AppState) {
    let client = match weather_client() {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create weather client");
            *state.weather_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load();
        let weather = config.weather.clone();
        let coordinates = (config.household.latitude, config.household.longitude);
        drop(config);
        let current = (weather.clone(), coordinates);
        let changed = previous.as_ref() != Some(&current);
        previous = Some(current);

        if !weather.enabled {
            disable_weather(&state, changed).await;
        } else if let (Some(latitude), Some(longitude)) = coordinates {
            if changed
                || last_poll
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(weather.poll_seconds))
            {
                last_poll = Some(Instant::now());
                poll_weather(
                    &state,
                    &client,
                    &weather.provider,
                    &weather.user_agent,
                    latitude,
                    longitude,
                )
                .await;
            }
        } else {
            *state.weather_status.write().await = "unconfigured".into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

fn weather_client() -> anyhow::Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Haven local-first home automation")
        .build()?)
}

async fn disable_weather(state: &AppState, config_changed: bool) {
    *state.weather_status.write().await = "disabled".into();
    if config_changed && state.weather_forecast.write().await.take().is_some() {
        let _ = state.tx.send(RealtimeEvent::WeatherChanged);
    }
}

async fn poll_weather(
    state: &AppState,
    client: &reqwest::Client,
    provider: &str,
    user_agent: &str,
    latitude: f64,
    longitude: f64,
) {
    let result = match provider {
        "open_meteo" => integrations::open_meteo::fetch(client, latitude, longitude).await,
        "met_no" => integrations::met_no::fetch(client, latitude, longitude, user_agent).await,
        provider => Err(anyhow::anyhow!("unsupported weather provider {provider}")),
    };
    match result {
        Ok(forecast) => {
            *state.weather_forecast.write().await = Some(forecast);
            *state.weather_status.write().await = "connected".into();
            let _ = state.tx.send(RealtimeEvent::WeatherChanged);
        }
        Err(error) => {
            *state.weather_status.write().await = "error".into();
            tracing::warn!(%error, %provider, "weather forecast update failed; retaining the last forecast");
        }
    }
}

pub(crate) async fn moon_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().moon.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable_moon(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            publish_moon_phase(&state).await;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn disable_moon(state: &AppState, config_changed: bool) {
    state.astronomy.write().await.moon_status = "disabled".into();
    if config_changed {
        state
            .discoveries
            .write()
            .await
            .retain(|device| device.protocol != "moon");
    }
}

async fn publish_moon_phase(state: &AppState) {
    let phase = integrations::moon::phase(chrono::Local::now().date_naive());
    ingest_observations_with_metadata(
        state,
        "moon:local",
        "Moon",
        "moon",
        None,
        Some("Haven".into()),
        Some("Local lunar calendar".into()),
        vec![ObservedCapability {
            name: None,
            kind: CapabilityKind::Enumeration,
            value: CapabilityValue::Text(phase.into()),
            unit: None,
            writable: false,
            options: integrations::moon::PHASES
                .iter()
                .map(|phase| (*phase).into())
                .collect(),
        }],
    )
    .await;
    state.astronomy.write().await.moon_status = "connected".into();
}
