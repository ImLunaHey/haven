use crate::{
    AppState,
    config::{PingConfig, PingTargetConfig, WakeOnLanConfig, WakeOnLanTargetConfig},
    domain::{CapabilityKind, CapabilityValue},
    integration_ingest::{ingest_observations, ingest_observations_with_metadata},
    integrations::{self, ObservedCapability},
};
use std::{collections::HashSet, time::Instant};
use tokio::time::Duration;

pub(crate) async fn ping_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().ping.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_ping_discoveries(&state, &config).await;
        }
        if !config.enabled {
            *state.ping_status.write().await = "disabled".into();
        } else if config.targets.is_empty() {
            *state.ping_status.write().await = "unconfigured".into();
        } else if poll_due(changed, last_poll, config.poll_seconds) {
            last_poll = Some(Instant::now());
            *state.ping_status.write().await = poll_ping_targets(&state, &config).await.into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn reconcile_ping_discoveries(state: &AppState, config: &PingConfig) {
    let addresses = config
        .targets
        .iter()
        .map(|target| ping_address(&target.address))
        .collect::<HashSet<_>>();
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "ping" || addresses.contains(&device.address));
}

async fn poll_ping_targets(state: &AppState, config: &PingConfig) -> &'static str {
    let mut failed = false;
    for target in &config.targets {
        match integrations::ping::probe(target, Duration::from_secs(config.timeout_seconds)).await {
            Ok(result) => {
                ingest_observations(
                    state,
                    &ping_address(&target.address),
                    &target.name,
                    "ping",
                    None,
                    integrations::ping::observations(&result),
                )
                .await;
            }
            Err(error) => {
                failed = true;
                tracing::warn!(target = %target.address, %error, "ping probe failed");
            }
        }
    }
    if failed { "error" } else { "connected" }
}

pub(crate) async fn wake_on_lan_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().wake_on_lan.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            reconcile_wake_discoveries(&state, &config).await;
        }
        if !config.enabled {
            *state.wake_on_lan_status.write().await = "disabled".into();
        } else if config.targets.is_empty() {
            *state.wake_on_lan_status.write().await = "unconfigured".into();
        } else if poll_due(changed, last_poll, config.poll_seconds) {
            last_poll = Some(Instant::now());
            *state.wake_on_lan_status.write().await =
                poll_wake_targets(&state, &config).await.into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn reconcile_wake_discoveries(state: &AppState, config: &WakeOnLanConfig) {
    let addresses = config
        .targets
        .iter()
        .map(|target| integrations::wake_on_lan::device_address(&target.mac))
        .collect::<HashSet<_>>();
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "wake_on_lan" || addresses.contains(&device.address));
}

async fn poll_wake_targets(state: &AppState, config: &WakeOnLanConfig) -> &'static str {
    let mut failed = false;
    for target in &config.targets {
        let (observations, probe_failed) = wake_observations(target, config).await;
        failed |= probe_failed;
        ingest_observations_with_metadata(
            state,
            &integrations::wake_on_lan::device_address(&target.mac),
            &target.name,
            "wake_on_lan",
            None,
            None,
            None,
            observations,
        )
        .await;
    }
    if failed { "error" } else { "connected" }
}

async fn wake_observations(
    target: &WakeOnLanTargetConfig,
    config: &WakeOnLanConfig,
) -> (Vec<ObservedCapability>, bool) {
    let mut observations = vec![ObservedCapability {
        name: None,
        kind: CapabilityKind::Wake,
        value: CapabilityValue::Text("ready".into()),
        unit: None,
        writable: true,
        options: vec![],
    }];
    if target.host.is_empty() {
        return (observations, false);
    }
    let ping_target = PingTargetConfig {
        address: target.host.clone(),
        name: target.name.clone(),
    };
    match integrations::ping::probe(&ping_target, Duration::from_secs(config.timeout_seconds)).await
    {
        Ok(result) => {
            observations.extend(integrations::ping::observations(&result));
            (observations, false)
        }
        Err(error) => {
            tracing::warn!(target = %target.name, %error, "Wake-on-LAN host probe failed");
            (observations, true)
        }
    }
}

fn poll_due(changed: bool, last_poll: Option<Instant>, poll_seconds: u64) -> bool {
    changed || last_poll.is_none_or(|last| last.elapsed() >= Duration::from_secs(poll_seconds))
}

fn ping_address(address: &str) -> String {
    format!("ping:{}", address.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_addresses_are_protocol_scoped_and_normalized() {
        assert_eq!(ping_address("SERVER.Local"), "ping:server.local");
    }
}
