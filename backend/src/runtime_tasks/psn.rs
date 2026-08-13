use std::{collections::HashSet, time::Duration};

use crate::{
    AppState,
    config::PsnConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::psn::{self, AccountSnapshot, PsnClient},
};

mod backoff;
use backoff::RetryBackoff;

const ACCOUNT_REFRESH_INTERVAL: Duration = Duration::from_secs(15 * 60);

struct CachedAccount {
    value: AccountSnapshot,
    refreshed_at: tokio::time::Instant,
}

struct PollSnapshot {
    devices: Vec<psn::PsnDevice>,
    overview: psn::PsnOverview,
}

pub(super) async fn adapter(state: AppState) {
    let mut client = None;
    let mut account = None;
    let mut known = HashSet::new();
    let mut previous_config = None;
    let mut retry_backoff = RetryBackoff::default();
    loop {
        let config = state.config.load().psn.clone();
        if previous_config.as_ref() != Some(&config) {
            client = None;
            account = None;
            previous_config = Some(config.clone());
            retry_backoff.reset();
        }
        if !config.enabled {
            clear(&state, &mut known).await;
            *state.psn_status.write().await = "disabled".into();
            retry_backoff.reset();
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        if client.is_none() {
            *state.psn_status.write().await = "starting".into();
            match PsnClient::connect(&config.npsso, config.timeout_seconds).await {
                Ok(connected) => client = Some(connected),
                Err(error) => {
                    record_failure(&state, &known, &error).await;
                    let delay = retry_backoff.failure(
                        Duration::from_secs(config.poll_seconds),
                        error.retry_after(),
                    );
                    sleep_until_change(&state, &config, delay).await;
                    continue;
                }
            }
        }
        let delay = match poll(client.as_mut().expect("PSN client"), &mut account).await {
            Ok(snapshot) => {
                publish(&state, &mut known, snapshot).await;
                *state.psn_status.write().await = if known.is_empty() {
                    "empty".into()
                } else {
                    "connected".into()
                };
                retry_backoff.reset();
                Duration::from_secs(config.poll_seconds)
            }
            Err(error) => {
                record_failure(&state, &known, &error).await;
                if error.requires_new_credential() {
                    client = None;
                }
                retry_backoff.failure(
                    Duration::from_secs(config.poll_seconds),
                    error.retry_after(),
                )
            }
        };
        sleep_until_change(&state, &config, delay).await;
    }
}

async fn poll(
    client: &mut PsnClient,
    cached: &mut Option<CachedAccount>,
) -> Result<PollSnapshot, psn::PsnError> {
    let stale = cached
        .as_ref()
        .is_none_or(|value| value.refreshed_at.elapsed() >= ACCOUNT_REFRESH_INTERVAL);
    if stale {
        *cached = Some(CachedAccount {
            value: client.account_snapshot().await?,
            refreshed_at: tokio::time::Instant::now(),
        });
    }
    let account = &cached.as_ref().expect("refreshed PSN account").value;
    let presence = client.presence(&account.account_id).await?;
    Ok(PollSnapshot {
        devices: psn::devices(account, &presence),
        overview: psn::overview(account, &presence),
    })
}

async fn publish(state: &AppState, known: &mut HashSet<String>, snapshot: PollSnapshot) {
    let seen = snapshot
        .devices
        .iter()
        .map(|device| device.address.clone())
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "psn").await;
    }
    for device in snapshot.devices {
        ingest_observations_with_metadata(
            state,
            &device.address,
            &device.name,
            "psn",
            None,
            Some("Sony Interactive Entertainment".into()),
            Some(device.model),
            device.observations,
        )
        .await;
    }
    *state.psn_overview.write().await = Some(snapshot.overview);
    *known = seen;
}

async fn record_failure(state: &AppState, known: &HashSet<String>, error: &psn::PsnError) {
    tracing::warn!(%error, "PlayStation Network polling failed");
    *state.psn_status.write().await = if error.requires_new_credential() {
        "reauthentication_required"
    } else {
        "error"
    }
    .into();
    if let Some(overview) = state.psn_overview.write().await.as_mut() {
        overview.available = false;
    }
    for address in known {
        ingest_availability(state, address, false, "psn").await;
    }
}

async fn clear(state: &AppState, known: &mut HashSet<String>) {
    *state.psn_overview.write().await = None;
    if known.is_empty() {
        return;
    }
    for address in known.iter() {
        ingest_availability(state, address, false, "psn").await;
    }
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "psn");
    known.clear();
}

async fn sleep_until_change(state: &AppState, current: &PsnConfig, duration: Duration) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().psn != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}
