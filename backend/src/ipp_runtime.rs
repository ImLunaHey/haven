use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::ipp,
};
use std::{collections::HashSet, time::Duration};

pub(crate) async fn ipp_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previously_enabled = false;
    loop {
        let config = state.config.load().ipp.clone();
        if !config.enabled {
            if previously_enabled {
                clear_discoveries(&state).await;
                known.clear();
            }
            *state.ipp_status.write().await = "disabled".into();
            previously_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previously_enabled = true;
        match scan(&state, &config, &mut known).await {
            Ok((found, connected)) => {
                *state.ipp_status.write().await = match (found, connected) {
                    (0, _) => "empty",
                    (found, connected) if found == connected => "connected",
                    (_, 0) => "error",
                    _ => "degraded",
                }
                .into();
            }
            Err(error) => {
                tracing::warn!(%error, "IPP printer discovery failed");
                *state.ipp_status.write().await = "error".into();
            }
        }
        sleep_until_change(
            &state,
            &config,
            Duration::from_secs(config.discovery_seconds),
        )
        .await;
    }
}

async fn scan(
    state: &AppState,
    config: &crate::config::IppConfig,
    known: &mut HashSet<String>,
) -> anyhow::Result<(usize, usize)> {
    let printers = ipp::discover(config.search_seconds).await?;
    let seen = printers
        .iter()
        .map(|printer| ipp::address(&printer.id))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "ipp").await;
    }
    let mut connected = 0usize;
    for printer in &printers {
        let address = ipp::address(&printer.id);
        match ipp::observe(config, printer).await {
            Ok(observations) => {
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &printer.name,
                    "ipp",
                    None,
                    printer.manufacturer.clone(),
                    printer.model.clone(),
                    observations,
                )
                .await;
                connected += 1;
            }
            Err(error) => {
                tracing::warn!(printer = %printer.name, %error, "IPP printer did not answer");
                ingest_availability(state, &address, false, "ipp").await;
            }
        }
    }
    *known = seen;
    Ok((printers.len(), connected))
}

async fn clear_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "ipp");
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::IppConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().ipp != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ipp_addresses_use_a_protocol_specific_stable_identity() {
        let address = crate::integrations::ipp::address("urn:uuid:office-printer");
        assert!(address.starts_with("ipp:"));
        assert_eq!(
            address,
            crate::integrations::ipp::address("urn:uuid:office-printer")
        );
    }
}
