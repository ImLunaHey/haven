use std::time::{Duration, Instant};

use crate::{
    AppState, RailOverview,
    config::RailConfig,
    domain::{CapabilityKind, CapabilityValue},
    integration_ingest::{ingest_availability, ingest_home_observations_with_metadata},
    integrations::{ObservedCapability, gtfs_rail},
};

struct ProviderRuntime {
    provider: gtfs_rail::Provider,
    network: Option<gtfs_rail::StaticNetwork>,
    schedule_loaded_at: Option<Instant>,
}

impl ProviderRuntime {
    fn new(provider: gtfs_rail::Provider) -> Self {
        Self {
            provider,
            network: None,
            schedule_loaded_at: None,
        }
    }
}

pub(crate) async fn rail_adapter(state: AppState) {
    let client = match reqwest::Client::builder()
        .user_agent(concat!(
            "Haven/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/imlunahey/home-automation)"
        ))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create European rail client");
            return;
        }
    };
    let mut providers = [
        ProviderRuntime::new(gtfs_rail::EUROSTAR),
        ProviderRuntime::new(gtfs_rail::SNCF),
    ];
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().rail.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            disable_unselected(&state, &config).await;
        }
        if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            for runtime in &mut providers {
                if provider_enabled(&config, runtime.provider.id) {
                    poll_provider(&state, &client, &config, runtime).await;
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn provider_enabled(config: &RailConfig, provider_id: &str) -> bool {
    match provider_id {
        "eurostar" => config.eurostar_enabled,
        "sncf" => config.sncf_enabled,
        _ => false,
    }
}

async fn poll_provider(
    state: &AppState,
    client: &reqwest::Client,
    config: &RailConfig,
    runtime: &mut ProviderRuntime,
) {
    let static_stale = runtime.schedule_loaded_at.is_none_or(|loaded| {
        loaded.elapsed() >= Duration::from_secs(config.static_refresh_hours * 3_600)
    });
    if static_stale {
        match gtfs_rail::fetch_static(client, runtime.provider).await {
            Ok(network) => {
                runtime.network = Some(network);
                runtime.schedule_loaded_at = Some(Instant::now());
            }
            Err(error) => {
                tracing::warn!(provider = runtime.provider.id, %error, "rail schedule update failed");
                if runtime.network.is_none() {
                    mark_error(state, runtime.provider.id).await;
                    return;
                }
            }
        }
    }
    let Some(network) = runtime.network.as_ref() else {
        return;
    };
    match gtfs_rail::fetch_realtime(client, runtime.provider).await {
        Ok(feed) => {
            let overview = gtfs_rail::assemble(network, feed, chrono::Utc::now());
            ingest_home_observations_with_metadata(
                state,
                &address(runtime.provider.id),
                &format!("{} live rail", runtime.provider.name),
                runtime.provider.id,
                None,
                Some(runtime.provider.name.into()),
                Some("Live European rail network".into()),
                observations(&overview),
            )
            .await;
            replace_overview(state, overview).await;
        }
        Err(error) => {
            tracing::warn!(provider = runtime.provider.id, %error, "rail realtime update failed; retaining the last sample");
            mark_error(state, runtime.provider.id).await;
        }
    }
}

fn observations(overview: &RailOverview) -> Vec<ObservedCapability> {
    vec![
        observation(
            "Feed connected",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
        ),
        observation(
            "Estimated live trains",
            CapabilityKind::Count,
            CapabilityValue::Number(overview.vehicles.len() as f64),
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

async fn replace_overview(state: &AppState, overview: RailOverview) {
    let mut overviews = state.rail_overviews.write().await;
    overviews.retain(|item| item.provider_id != overview.provider_id);
    overviews.push(overview);
    overviews.sort_by(|a, b| a.provider_name.cmp(&b.provider_name));
}

async fn mark_error(state: &AppState, provider_id: &str) {
    ingest_availability(state, &address(provider_id), false, provider_id).await;
    if let Some(overview) = state
        .rail_overviews
        .write()
        .await
        .iter_mut()
        .find(|item| item.provider_id == provider_id)
    {
        overview.status = "error".into();
    }
}

async fn disable_unselected(state: &AppState, config: &RailConfig) {
    state
        .rail_overviews
        .write()
        .await
        .retain(|overview| provider_enabled(config, &overview.provider_id));
    state.discoveries.write().await.retain(|device| {
        !matches!(device.protocol.as_str(), "eurostar" | "sncf")
            || provider_enabled(config, &device.protocol)
    });
}

fn address(provider_id: &str) -> String {
    format!("rail:{provider_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_flags_are_independent() {
        let config = RailConfig {
            eurostar_enabled: true,
            sncf_enabled: false,
            ..RailConfig::default()
        };
        assert!(provider_enabled(&config, "eurostar"));
        assert!(!provider_enabled(&config, "sncf"));
    }
}
