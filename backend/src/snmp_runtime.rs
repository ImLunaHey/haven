use crate::{
    AppState,
    config::{SnmpConfig, SnmpDeviceConfig, SnmpVersion},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::snmp,
};
use std::{collections::HashSet, time::Instant};
use tokio::time::Duration;

pub(crate) async fn snmp_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().snmp.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_discoveries(&state, &config).await;
        }
        if !config.enabled {
            *state.snmp_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.snmp_status.write().await = "unconfigured".into();
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_devices(&state, &config).await;
            *state.snmp_status.write().await = poll_status(failures, config.devices.len()).into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn reconcile_discoveries(state: &AppState, config: &SnmpConfig) {
    let addresses = config
        .devices
        .iter()
        .map(|device| snmp::address(&device.id))
        .collect::<HashSet<_>>();
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "snmp" || addresses.contains(&device.address));
}

async fn poll_devices(state: &AppState, config: &SnmpConfig) -> usize {
    let polls = config.devices.iter().cloned().map(|device| async move {
        let result = snmp::poll(&device, config.timeout_seconds).await;
        (device, result)
    });
    let mut failures = 0;
    for (device, result) in futures::future::join_all(polls).await {
        let address = snmp::address(&device.id);
        match result {
            Ok(observations) => {
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &device.name,
                    "snmp",
                    None,
                    Some("SNMP".into()),
                    Some(version_label(&device).into()),
                    observations,
                )
                .await;
            }
            Err(error) => {
                failures += 1;
                ingest_availability(state, &address, false, "snmp").await;
                tracing::warn!(device = %device.id, %error, "SNMP device poll failed");
            }
        }
    }
    failures
}

fn version_label(device: &SnmpDeviceConfig) -> &'static str {
    match device.version {
        SnmpVersion::V1 => "SNMPv1 device",
        SnmpVersion::V2c => "SNMPv2c device",
        SnmpVersion::V3 => "SNMPv3 device",
    }
}

fn poll_status(failures: usize, total: usize) -> &'static str {
    match failures {
        0 => "connected",
        count if count == total => "error",
        _ => "degraded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_distinguishes_partial_and_total_failure() {
        assert_eq!(poll_status(0, 3), "connected");
        assert_eq!(poll_status(1, 3), "degraded");
        assert_eq!(poll_status(3, 3), "error");
    }

    #[test]
    fn reports_protocol_version_only_as_advanced_metadata() {
        let device = SnmpDeviceConfig {
            version: SnmpVersion::V3,
            ..SnmpDeviceConfig::default()
        };
        assert_eq!(version_label(&device), "SNMPv3 device");
    }
}
