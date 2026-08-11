use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::samsung_tv,
};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

pub(crate) async fn samsung_tv_adapter(state: AppState) {
    let mut known = HashSet::new();
    let mut previously_enabled = false;
    loop {
        let config = state.config.load().samsung_tv.clone();
        if !config.enabled {
            if previously_enabled {
                clear(&state).await;
                known.clear();
            }
            state.samsung_tv.set_status("disabled").await;
            previously_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previously_enabled = true;
        match scan(&state, &config, &mut known).await {
            Ok((found, online)) => {
                let status = match (found, online) {
                    (0, _) => "empty",
                    (found, online) if found == online => "connected",
                    (_, 0) => "error",
                    _ => "degraded",
                };
                state.samsung_tv.set_status(status).await;
            }
            Err(error) => {
                tracing::warn!(%error, "Samsung TV discovery failed");
                state.samsung_tv.set_status("error").await;
            }
        }
        sleep_until_change(&state, &config, Duration::from_secs(config.scan_seconds)).await;
    }
}

async fn scan(
    state: &AppState,
    config: &crate::config::SamsungTvConfig,
    known: &mut HashSet<String>,
) -> anyhow::Result<(usize, usize)> {
    let devices = samsung_tv::discover(config).await?;
    let seen = devices
        .iter()
        .map(|device| samsung_tv::address(&device.id))
        .collect::<HashSet<_>>();
    for address in known.difference(&seen) {
        ingest_availability(state, address, false, "samsung_tv").await;
    }
    let mut current = HashMap::new();
    let mut online = 0;
    for device in devices {
        let address = samsung_tv::address(&device.id);
        match observe_one(state, config, device).await {
            Ok(device) => {
                online += 1;
                current.insert(address, device);
            }
            Err(error) => {
                tracing::debug!(%error, samsung_tv = %address, "Samsung TV state unavailable");
                ingest_availability(state, &address, false, "samsung_tv").await;
            }
        }
    }
    state.samsung_tv.replace_devices(current).await;
    *known = seen;
    Ok((devices_len(known), online))
}

async fn observe_one(
    state: &AppState,
    config: &crate::config::SamsungTvConfig,
    device: samsung_tv::SamsungTvDevice,
) -> anyhow::Result<samsung_tv::SamsungTvDevice> {
    let storage = samsung_tv::token_storage_path(&config.token_storage)?;
    let token = state.samsung_tv.token(storage, &device.id).await?;
    let address = samsung_tv::address(&device.id);
    let (snapshot, returned_token, observations) =
        samsung_tv::observe(config, &device, token.as_deref()).await?;
    if let Some(returned_token) = returned_token.filter(|value| Some(value) != token.as_ref()) {
        state
            .samsung_tv
            .remember_token(storage, &snapshot.id, returned_token)
            .await?;
    }
    ingest_observations_with_metadata(
        state,
        &address,
        &snapshot.name,
        "samsung_tv",
        None,
        Some("Samsung".into()),
        snapshot.model.clone(),
        observations,
    )
    .await;
    Ok(snapshot)
}

fn devices_len(known: &HashSet<String>) -> usize {
    known.len()
}

async fn clear(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "samsung_tv");
    state.samsung_tv.clear().await;
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::SamsungTvConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().samsung_tv != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_count_comes_from_stable_seen_addresses() {
        assert_eq!(devices_len(&HashSet::from(["samsung-tv:one".into()])), 1);
    }
}
