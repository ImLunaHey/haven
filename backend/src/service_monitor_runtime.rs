use crate::{
    AppState,
    config::{RecipeTargetConfig, ServiceMonitorConfig, ServiceTargetConfig},
    integration_ingest::ingest_observations_with_metadata,
    integration_recipes::{self, DeliveryKind},
    integrations::{recipe_monitor, service_monitor},
};
use reqwest::Client;
use std::{collections::HashSet, time::Instant};

pub(crate) async fn service_monitor_adapter(state: AppState) {
    let Some(client) = service_client(&state).await else {
        return;
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().services.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed || !config.enabled {
            reconcile_discoveries(&state, &config).await;
        }
        if !config.enabled || target_count(&config) == 0 {
            set_status(&state, "disabled").await;
        } else if changed
            || last_poll.is_none_or(|last| {
                last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
            })
        {
            last_poll = Some(Instant::now());
            let (failures, total) = poll_targets(&state, &client, &config).await;
            set_status(&state, status_for(failures, total)).await;
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn service_client(state: &AppState) -> Option<Client> {
    match Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .cookie_store(true)
        .build()
    {
        Ok(client) => Some(client),
        Err(error) => {
            tracing::error!(%error, "could not create service monitor HTTP client");
            set_status(state, "error").await;
            None
        }
    }
}

async fn reconcile_discoveries(state: &AppState, config: &ServiceMonitorConfig) {
    let mut addresses = config
        .targets
        .iter()
        .map(|target| {
            format!(
                "service:{}:{}",
                service_monitor::domain(target.kind),
                target.id
            )
        })
        .collect::<HashSet<_>>();
    addresses.extend(
        config
            .recipe_targets
            .iter()
            .map(|target| format!("service:{}:{}", target.domain.trim(), target.id)),
    );
    state.discoveries.write().await.retain(|device| {
        !device.address.starts_with("service:") || addresses.contains(&device.address)
    });
}

async fn poll_targets(
    state: &AppState,
    client: &Client,
    config: &ServiceMonitorConfig,
) -> (usize, usize) {
    let native_failures = poll_native_targets(state, client, &config.targets).await;
    let recipe_targets = config
        .recipe_targets
        .iter()
        .filter(|target| is_pollable_recipe(target))
        .collect::<Vec<_>>();
    let recipe_failures = poll_recipe_targets(state, client, &recipe_targets).await;
    (
        native_failures + recipe_failures,
        config.targets.len() + recipe_targets.len(),
    )
}

async fn poll_native_targets(
    state: &AppState,
    client: &Client,
    targets: &[ServiceTargetConfig],
) -> usize {
    let polls = targets
        .iter()
        .map(|target| async move { (target, service_monitor::poll(client, target).await) });
    let mut failures = 0;
    for (target, result) in futures::future::join_all(polls).await {
        match result {
            Ok(sample) => {
                ingest_observations_with_metadata(
                    state,
                    &format!("service:{}:{}", sample.protocol, target.id),
                    &target.name,
                    sample.protocol,
                    None,
                    Some(sample.manufacturer.into()),
                    Some(sample.model.into()),
                    sample.observations,
                )
                .await;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(service_id = %target.id, domain = service_monitor::domain(target.kind), %error, "service poll failed");
            }
        }
    }
    failures
}

async fn poll_recipe_targets(
    state: &AppState,
    client: &Client,
    targets: &[&RecipeTargetConfig],
) -> usize {
    let polls = targets
        .iter()
        .map(|target| async move { (*target, recipe_monitor::poll(client, target).await) });
    let mut failures = 0;
    for (target, result) in futures::future::join_all(polls).await {
        match result {
            Ok(sample) => {
                ingest_observations_with_metadata(
                    state,
                    &format!("service:{}:{}", sample.protocol, target.id),
                    &target.name,
                    &sample.protocol,
                    None,
                    Some(sample.manufacturer),
                    Some(sample.model),
                    sample.observations,
                )
                .await;
            }
            Err(error) => {
                failures += 1;
                tracing::warn!(service_id = %target.id, domain = %target.domain, %error, "recipe service poll failed");
            }
        }
    }
    failures
}

fn is_pollable_recipe(target: &RecipeTargetConfig) -> bool {
    integration_recipes::find(target.domain.trim())
        .is_some_and(|recipe| recipe.delivery == DeliveryKind::Poll)
}

fn target_count(config: &ServiceMonitorConfig) -> usize {
    config.targets.len()
        + config
            .recipe_targets
            .iter()
            .filter(|target| is_pollable_recipe(target))
            .count()
}

fn status_for(failures: usize, total: usize) -> &'static str {
    if failures == 0 {
        "connected"
    } else if failures == total {
        "error"
    } else {
        "degraded"
    }
}

async fn set_status(state: &AppState, status: &str) {
    *state.service_monitor_status.write().await = status.into();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate_status_distinguishes_partial_and_total_failure() {
        assert_eq!(status_for(0, 3), "connected");
        assert_eq!(status_for(1, 3), "degraded");
        assert_eq!(status_for(3, 3), "error");
    }
}
