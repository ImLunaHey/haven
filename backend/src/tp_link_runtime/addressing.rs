use std::sync::Arc;

use crate::{
    AppState,
    config::{TpLinkConfig, TpLinkDeviceConfig},
    integrations::tp_link::{self, DeviceSnapshot, TpLinkCandidate},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AddressUpdate {
    device_id: String,
    previous_host: String,
    hardware_id: String,
    host: String,
}

pub(super) async fn reconcile_candidates(
    state: &AppState,
    config: &TpLinkConfig,
    candidates: &[TpLinkCandidate],
) {
    let mut updates = Vec::new();
    for device in &config.devices {
        let Some(candidate) = candidate_for(device, candidates) else {
            continue;
        };
        if device.host == candidate.host && !device.hardware_id.is_empty() {
            continue;
        }
        let mut probe = device.clone();
        probe.host.clone_from(&candidate.host);
        match tp_link::poll(&probe, config.timeout_seconds).await {
            Ok(snapshot) if snapshot.hardware_id.as_deref() == Some(candidate.id.as_str()) => {
                updates.push(AddressUpdate {
                    device_id: device.id.clone(),
                    previous_host: device.host.clone(),
                    hardware_id: candidate.id.clone(),
                    host: candidate.host.clone(),
                });
            }
            Ok(_) => {
                tracing::warn!(device_id = %device.id, discovered_host = %candidate.host, "TP-Link discovery response did not match the device's verified identity")
            }
            Err(error) => {
                tracing::warn!(%error, device_id = %device.id, discovered_host = %candidate.host, "TP-Link discovered address could not be verified")
            }
        }
    }
    persist_updates(state, &updates).await;
}

pub(super) fn learned_update(
    device: &TpLinkDeviceConfig,
    snapshot: &DeviceSnapshot,
) -> Option<AddressUpdate> {
    if !device.hardware_id.is_empty() {
        return None;
    }
    Some(AddressUpdate {
        device_id: device.id.clone(),
        previous_host: device.host.clone(),
        hardware_id: snapshot.hardware_id.clone()?,
        host: device.host.clone(),
    })
}

pub(super) async fn persist_updates(state: &AppState, updates: &[AddressUpdate]) {
    if updates.is_empty() {
        return;
    }
    let _guard = state.config_write_lock.lock().await;
    let mut next = (*state.config.load_full()).clone();
    if !apply_updates(&mut next.tp_link, updates) {
        return;
    }
    let Some(path) = state.config_path.as_ref().map(|path| path.as_ref().clone()) else {
        tracing::warn!(
            "TP-Link address change is active for this process but cannot be saved without a configuration file"
        );
        state.config.store(Arc::new(next));
        return;
    };
    match crate::integration_settings_api::save_config(next, path).await {
        Ok(saved) => {
            state.config.store(Arc::new(saved));
            tracing::info!(
                count = updates.len(),
                "TP-Link hardware addresses reconciled after local discovery"
            );
        }
        Err((_, error)) => {
            tracing::warn!(%error, "TP-Link discovered addresses could not be saved")
        }
    }
}

fn candidate_for<'a>(
    device: &TpLinkDeviceConfig,
    candidates: &'a [TpLinkCandidate],
) -> Option<&'a TpLinkCandidate> {
    if !device.hardware_id.is_empty() {
        return candidates
            .iter()
            .find(|candidate| candidate.id.eq_ignore_ascii_case(&device.hardware_id));
    }
    candidates
        .iter()
        .find(|candidate| candidate.id.eq_ignore_ascii_case(&device.id))
        .or_else(|| {
            candidates
                .iter()
                .find(|candidate| candidate.host.eq_ignore_ascii_case(&device.host))
        })
}

fn apply_updates(config: &mut TpLinkConfig, updates: &[AddressUpdate]) -> bool {
    let mut changed = false;
    for update in updates {
        let Some(device) = config
            .devices
            .iter_mut()
            .find(|device| device.id == update.device_id && device.host == update.previous_host)
        else {
            continue;
        };
        if !device.hardware_id.is_empty()
            && !device.hardware_id.eq_ignore_ascii_case(&update.hardware_id)
        {
            continue;
        }
        changed |= device.host != update.host || device.hardware_id != update.hardware_id;
        device.host.clone_from(&update.host);
        device.hardware_id.clone_from(&update.hardware_id);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, hardware_id: &str, host: &str) -> TpLinkDeviceConfig {
        TpLinkDeviceConfig {
            id: id.into(),
            hardware_id: hardware_id.into(),
            host: host.into(),
            ..TpLinkDeviceConfig::default()
        }
    }

    fn candidate(id: &str, host: &str) -> TpLinkCandidate {
        TpLinkCandidate {
            id: id.into(),
            name: "Desk plug".into(),
            host: host.into(),
            model: Some("P110".into()),
            protocol: "klap_v2".into(),
        }
    }

    #[test]
    fn stored_hardware_identity_follows_a_new_address() {
        let device = device("desk", "aabbccdd", "192.0.2.10");
        let candidates = [candidate("aabbccdd", "192.0.2.44")];
        assert_eq!(
            candidate_for(&device, &candidates).unwrap().host,
            "192.0.2.44"
        );
    }

    #[test]
    fn existing_manual_device_can_learn_identity_at_its_known_address() {
        let device = device("desk", "", "192.0.2.10");
        let candidates = [candidate("aabbccdd", "192.0.2.10")];
        assert_eq!(candidate_for(&device, &candidates).unwrap().id, "aabbccdd");
    }

    #[test]
    fn stale_probe_cannot_overwrite_a_concurrent_manual_address_change() {
        let mut config = TpLinkConfig {
            devices: vec![device("desk", "aabbccdd", "192.0.2.99")],
            ..TpLinkConfig::default()
        };
        let changed = apply_updates(
            &mut config,
            &[AddressUpdate {
                device_id: "desk".into(),
                previous_host: "192.0.2.10".into(),
                hardware_id: "aabbccdd".into(),
                host: "192.0.2.44".into(),
            }],
        );
        assert!(!changed);
        assert_eq!(config.devices[0].host, "192.0.2.99");
    }
}
