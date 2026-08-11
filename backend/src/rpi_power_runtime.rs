use crate::{
    AppState,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::rpi_power,
};
use std::time::Duration;

const ADDRESS: &str = "rpi-power:host";

pub(crate) async fn rpi_power_adapter(state: AppState) {
    let mut previously_enabled = false;
    loop {
        let config = state.config.load().rpi_power.clone();
        if !config.enabled {
            if previously_enabled {
                clear_discovery(&state).await;
            }
            *state.rpi_power_status.write().await = "disabled".into();
            previously_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        previously_enabled = true;
        match rpi_power::discover() {
            Some(source) => match rpi_power::read(&source) {
                Ok(status) => {
                    ingest_observations_with_metadata(
                        &state,
                        ADDRESS,
                        "Raspberry Pi power",
                        "rpi_power",
                        None,
                        Some("Raspberry Pi".into()),
                        Some("Power supply monitor".into()),
                        rpi_power::observations(status),
                    )
                    .await;
                    *state.rpi_power_status.write().await = "connected".into();
                }
                Err(error) => {
                    tracing::warn!(%error, "Raspberry Pi power status could not be read");
                    ingest_availability(&state, ADDRESS, false, "rpi_power").await;
                    *state.rpi_power_status.write().await = "error".into();
                }
            },
            None => {
                clear_discovery(&state).await;
                *state.rpi_power_status.write().await = "unsupported".into();
            }
        }
        sleep_until_change(&state, &config, Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn clear_discovery(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "rpi_power");
}

async fn sleep_until_change(
    state: &AppState,
    current: &crate::config::RpiPowerConfig,
    duration: Duration,
) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &state.config.load().rpi_power != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_power_uses_one_stable_protocol_identity() {
        assert_eq!(ADDRESS, "rpi-power:host");
        assert_ne!(ADDRESS, "system-monitor:host");
    }
}
