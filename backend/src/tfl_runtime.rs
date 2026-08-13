use std::time::{Duration, Instant};

use crate::{
    AppState,
    config::TflConfig,
    domain::{CapabilityKind, CapabilityValue},
    integration_ingest::{ingest_availability, ingest_home_observations_with_metadata},
    integrations::{ObservedCapability, tfl},
    world_models::TflOverview,
};

const PROTOCOL: &str = "tfl";
const ADDRESS: &str = "tfl:rail";

pub(crate) async fn tfl_adapter(state: AppState) {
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
            tracing::error!(%error, "could not create TfL client");
            *state.tfl_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().tfl.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            if changed {
                clear_discovery(&state).await;
            }
            last_poll = Some(Instant::now());
            poll(&state, &client, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, client: &reqwest::Client, config: &TflConfig) {
    match tfl::fetch(client, &config.line_ids, &config.app_key).await {
        Ok(overview) => {
            let status = overview.status.clone();
            ingest_home_observations_with_metadata(
                state,
                ADDRESS,
                "London transport",
                PROTOCOL,
                None,
                Some("Transport for London".into()),
                Some("Live rail network".into()),
                observations(&overview),
            )
            .await;
            *state.tfl_overview.write().await = Some(overview);
            *state.tfl_status.write().await = status;
        }
        Err(error) => {
            tracing::warn!(%error, "TfL rail update failed; retaining the last sample");
            ingest_availability(state, ADDRESS, false, PROTOCOL).await;
            *state.tfl_status.write().await = "error".into();
            if let Some(overview) = state.tfl_overview.write().await.as_mut() {
                overview.status = "error".into();
            }
        }
    }
}

fn observations(overview: &TflOverview) -> Vec<ObservedCapability> {
    let disrupted = overview
        .lines
        .iter()
        .filter(|line| line.severity < 10)
        .count();
    vec![
        observation(
            "API connected",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
        ),
        observation(
            "Network status",
            CapabilityKind::Enumeration,
            CapabilityValue::Text(if disrupted == 0 { "good" } else { "disrupted" }.into()),
        ),
        observation(
            "Monitored lines",
            CapabilityKind::Count,
            CapabilityValue::Number(overview.lines.len() as f64),
        ),
        observation(
            "Estimated live trains",
            CapabilityKind::Count,
            CapabilityValue::Number(overview.vehicles.len() as f64),
        ),
        observation(
            "Disrupted lines",
            CapabilityKind::Count,
            CapabilityValue::Number(disrupted as f64),
        ),
        observation(
            "Last update",
            CapabilityKind::Timestamp,
            CapabilityValue::Text(overview.generated_at.to_rfc3339()),
        ),
    ]
}

fn observation(name: &str, kind: CapabilityKind, value: CapabilityValue) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable: false,
        options: vec![],
    }
}

async fn disable(state: &AppState, config_changed: bool) {
    *state.tfl_status.write().await = "disabled".into();
    if config_changed {
        *state.tfl_overview.write().await = None;
        clear_discovery(state).await;
    }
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
    use chrono::Utc;

    use super::*;

    #[test]
    fn service_summary_is_read_only() {
        let output = observations(&TflOverview {
            generated_at: Utc::now(),
            status: "connected".into(),
            lines: vec![],
            vehicles: vec![],
        });
        assert!(output.iter().all(|item| !item.writable));
        assert_eq!(ADDRESS, "tfl:rail");
    }
}
