use std::time::{Duration, Instant};

use crate::{
    AppState,
    config::TuyaCloudConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::tuya_cloud,
};

#[derive(Clone, Copy)]
enum Provider {
    Tuya,
    SmartLife,
}

impl Provider {
    fn protocol(self) -> &'static str {
        match self {
            Self::Tuya => "tuya",
            Self::SmartLife => "smart_life",
        }
    }

    fn manufacturer(self) -> &'static str {
        match self {
            Self::Tuya => "Tuya",
            Self::SmartLife => "Smart Life",
        }
    }

    fn config(self, state: &AppState) -> TuyaCloudConfig {
        let config = state.config.load();
        match self {
            Self::Tuya => config.tuya.clone(),
            Self::SmartLife => config.smart_life.clone(),
        }
    }

    async fn set_status(self, state: &AppState, status: &str) {
        match self {
            Self::Tuya => *state.tuya_status.write().await = status.into(),
            Self::SmartLife => *state.smart_life_status.write().await = status.into(),
        }
    }
}

pub(crate) async fn tuya_adapter(state: AppState) {
    adapter(state, Provider::Tuya).await;
}

pub(crate) async fn smart_life_adapter(state: AppState) {
    adapter(state, Provider::SmartLife).await;
}

async fn adapter(state: AppState, provider: Provider) {
    let mut previous = None;
    let mut client = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = provider.config(&state);
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            provider.set_status(&state, "disabled").await;
            client = None;
            if changed {
                clear_discovery(&state, provider.protocol()).await;
            }
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            if changed {
                clear_discovery(&state, provider.protocol()).await;
                client = tuya_cloud::Client::new(&config).ok();
            }
            last_poll = Some(Instant::now());
            match client.as_ref() {
                Some(client) => poll(&state, provider, client).await,
                None => provider.set_status(&state, "error").await,
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, provider: Provider, client: &tuya_cloud::Client) {
    match client.devices().await {
        Ok(devices) => {
            for snapshot in devices {
                let address = tuya_cloud::device_address(provider.protocol(), &snapshot.device.id);
                let online = snapshot.device.online;
                let model = snapshot
                    .device
                    .product_name
                    .clone()
                    .or(snapshot.device.product_id.clone())
                    .or_else(|| Some(snapshot.device.category.clone()));
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &snapshot.device.name,
                    provider.protocol(),
                    None,
                    Some(provider.manufacturer().into()),
                    model,
                    tuya_cloud::observations(&snapshot),
                )
                .await;
                if !online {
                    ingest_availability(state, &address, false, provider.protocol()).await;
                }
            }
            provider.set_status(state, "connected").await;
        }
        Err(error) => {
            tracing::warn!(%error, provider = provider.protocol(), "linked Tuya account update failed; retaining the last sample");
            mark_claimed_devices_unavailable(state, provider.protocol()).await;
            let status = match error {
                tuya_cloud::TuyaCloudError::Authentication => "authentication_required",
                tuya_cloud::TuyaCloudError::Forbidden => "permission_required",
                tuya_cloud::TuyaCloudError::RateLimited => "rate_limited",
                _ => "error",
            };
            provider.set_status(state, status).await;
        }
    }
}

async fn mark_claimed_devices_unavailable(state: &AppState, protocol: &str) {
    let addresses = {
        let home = state.home.read().await;
        home.devices()
            .filter(|device| device.metadata.protocol.as_deref() == Some(protocol))
            .filter_map(|device| device.metadata.address.clone())
            .collect::<Vec<_>>()
    };
    for address in addresses {
        ingest_availability(state, &address, false, protocol).await;
    }
}

async fn clear_discovery(state: &AppState, protocol: &str) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != protocol);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brands_keep_separate_provider_native_identities() {
        assert_eq!(Provider::Tuya.protocol(), "tuya");
        assert_eq!(Provider::SmartLife.protocol(), "smart_life");
        assert_eq!(
            tuya_cloud::device_address("smart_life", "device"),
            "smart_life:device"
        );
    }
}
