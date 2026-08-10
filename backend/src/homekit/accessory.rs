use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use futures::StreamExt;
use hap_controller::{AccessoryHandle, CharValue, CharacteristicType, ConnectionState};
use tokio::sync::{Mutex, mpsc};

use super::{
    CommandTarget, HomeKitError, HomeKitObservationBatch, HomeKitService,
    codec::{
        accessory_address, characteristic_text, command_key, observation, observation_from_value,
    },
    events::{RuntimeEvent, send_availability, send_observations},
};
use crate::domain::CapabilityKind;
use crate::integrations;

impl HomeKitService {
    pub(super) async fn register_handle(
        &self,
        accessory_id: String,
        mut handle: AccessoryHandle,
    ) -> Result<(), HomeKitError> {
        let accessories = handle
            .accessories()
            .await
            .map_err(|error| HomeKitError::Protocol(error.to_string()))?
            .to_vec();
        let mut event_targets = HashMap::new();
        let mut poll_ids = Vec::new();
        let mut batches = Vec::new();
        let expected_generation = self.generation.load(Ordering::SeqCst);
        for accessory in &accessories {
            let batch = self
                .register_accessory(
                    &accessory_id,
                    accessory,
                    &mut handle,
                    &mut event_targets,
                    &mut poll_ids,
                )
                .await;
            if let Some(batch) = batch {
                batches.push(batch);
            }
        }
        self.spawn_event_monitor(&mut handle, event_targets.clone(), expected_generation);
        self.spawn_connection_monitor(&handle, &event_targets, expected_generation);
        let handle = Arc::new(Mutex::new(handle));
        self.handles
            .write()
            .await
            .insert(accessory_id, handle.clone());
        self.spawn_poll_monitor(handle, poll_ids, event_targets, expected_generation);
        for batch in batches {
            let address = batch.address.clone();
            send_observations(&self.events, batch);
            send_availability(&self.events, address, true);
        }
        Ok(())
    }

    async fn register_accessory(
        &self,
        accessory_id: &str,
        accessory: &hap_controller::Accessory,
        handle: &mut AccessoryHandle,
        event_targets: &mut EventTargets,
        poll_ids: &mut Vec<(u64, u64)>,
    ) -> Option<HomeKitObservationBatch> {
        let address = accessory_address(accessory_id, accessory.aid);
        self.accessory_addresses
            .write()
            .await
            .entry(accessory_id.into())
            .or_default()
            .insert(address.clone());
        let name = characteristic_text(accessory, CharacteristicType::Name)
            .unwrap_or_else(|| format!("HomeKit accessory {}", accessory.aid));
        let manufacturer = characteristic_text(accessory, CharacteristicType::Manufacturer);
        let model = characteristic_text(accessory, CharacteristicType::Model);
        let mut observations = Vec::new();
        for service in &accessory.services {
            for characteristic in &service.characteristics {
                self.register_characteristic(
                    accessory_id,
                    &address,
                    accessory.aid,
                    characteristic,
                    handle,
                    event_targets,
                    poll_ids,
                    &mut observations,
                )
                .await;
            }
        }
        (!observations.is_empty()).then_some(HomeKitObservationBatch {
            address,
            name,
            manufacturer,
            model,
            observations,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn register_characteristic(
        &self,
        accessory_id: &str,
        address: &str,
        aid: u64,
        characteristic: &hap_controller::Characteristic,
        handle: &mut AccessoryHandle,
        event_targets: &mut EventTargets,
        poll_ids: &mut Vec<(u64, u64)>,
        observations: &mut Vec<integrations::ObservedCapability>,
    ) {
        let Some((kind, value, unit)) =
            observation(&characteristic.char_type, characteristic.value.as_ref())
        else {
            return;
        };
        let writable = characteristic.perms.write;
        observations.push(integrations::ObservedCapability {
            name: None,
            kind: kind.clone(),
            value,
            unit,
            writable,
            options: Vec::new(),
        });
        event_targets.insert(
            (aid, characteristic.iid),
            (address.into(), kind.clone(), writable),
        );
        if characteristic.perms.read {
            poll_ids.push((aid, characteristic.iid));
        }
        if writable {
            self.commands.write().await.insert(
                command_key(address, &kind),
                CommandTarget {
                    accessory_id: accessory_id.into(),
                    aid,
                    iid: characteristic.iid,
                    characteristic: characteristic.char_type.clone(),
                },
            );
        }
        if characteristic.perms.events
            && let Err(error) = handle.subscribe(aid, characteristic.iid).await
        {
            tracing::debug!(%error, "HomeKit characteristic does not accept subscriptions");
        }
    }

    fn spawn_event_monitor(
        &self,
        handle: &mut AccessoryHandle,
        targets: EventTargets,
        expected_generation: u64,
    ) {
        let mut events = Box::pin(handle.events());
        let sender = self.events.clone();
        let generation = self.generation.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    event = events.next() => match event {
                        Some(event) => {
                            emit_observation(&sender, &targets, event.aid, event.iid, &event.value);
                        }
                        None => return,
                    },
                    _ = tokio::time::sleep(Duration::from_secs(5)) => {
                        if generation.load(Ordering::SeqCst) != expected_generation {
                            return;
                        }
                    }
                }
            }
        });
    }

    fn spawn_connection_monitor(
        &self,
        handle: &AccessoryHandle,
        targets: &EventTargets,
        expected_generation: u64,
    ) {
        let mut states = Box::pin(handle.connection_state());
        let sender = self.events.clone();
        let generation = self.generation.clone();
        let addresses = target_addresses(targets);
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    state = states.next() => match state {
                        Some(state) => emit_availability(
                            &sender,
                            &addresses,
                            connection_available(&state),
                        ),
                        None => return,
                    },
                    _ = tokio::time::sleep(Duration::from_secs(5)) => {
                        if generation.load(Ordering::SeqCst) != expected_generation {
                            return;
                        }
                    }
                }
            }
        });
    }

    fn spawn_poll_monitor(
        &self,
        handle: Arc<Mutex<AccessoryHandle>>,
        poll_ids: Vec<(u64, u64)>,
        targets: EventTargets,
        expected_generation: u64,
    ) {
        let sender = self.events.clone();
        let generation = self.generation.clone();
        let addresses = target_addresses(&targets);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut health = HeartbeatHealth::default();
            loop {
                interval.tick().await;
                if generation.load(Ordering::SeqCst) != expected_generation {
                    return;
                }
                match handle.lock().await.read_many(&poll_ids).await {
                    Ok(readings) => {
                        if health.record(true).is_some() {
                            emit_availability(&sender, &addresses, true);
                        }
                        for ((aid, iid), value) in readings {
                            emit_observation(&sender, &targets, aid, iid, &value);
                        }
                    }
                    Err(error) => {
                        tracing::debug!(%error, "HomeKit heartbeat read failed");
                        if health.record(false) == Some(false) {
                            emit_availability(&sender, &addresses, false);
                        }
                    }
                }
            }
        });
    }

    pub(super) async fn mark_all_unavailable(&self) {
        let addresses = self
            .accessory_addresses
            .read()
            .await
            .values()
            .flat_map(|addresses| addresses.iter().cloned())
            .collect::<HashSet<_>>();
        emit_availability(&self.events, &addresses, false);
    }
}

type EventTargets = HashMap<(u64, u64), (String, CapabilityKind, bool)>;

fn emit_observation(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    targets: &EventTargets,
    aid: u64,
    iid: u64,
    raw: &CharValue,
) {
    let Some((address, kind, writable)) = targets.get(&(aid, iid)) else {
        return;
    };
    let Some((_, value, unit)) = observation_from_value(kind, raw) else {
        return;
    };
    send_availability(sender, address, true);
    send_observations(
        sender,
        HomeKitObservationBatch {
            address: address.clone(),
            name: "HomeKit accessory".into(),
            manufacturer: None,
            model: None,
            observations: vec![integrations::ObservedCapability {
                name: None,
                kind: kind.clone(),
                value,
                unit,
                writable: *writable,
                options: Vec::new(),
            }],
        },
    );
}

fn target_addresses(targets: &EventTargets) -> HashSet<String> {
    targets
        .values()
        .map(|(address, _, _)| address.clone())
        .collect()
}

fn emit_availability(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    addresses: &HashSet<String>,
    available: bool,
) {
    for address in addresses {
        send_availability(sender, address, available);
    }
}

fn connection_available(state: &ConnectionState) -> bool {
    matches!(state, ConnectionState::Connected)
}

#[derive(Default)]
struct HeartbeatHealth {
    failures: u8,
    offline: bool,
}

impl HeartbeatHealth {
    fn record(&mut self, succeeded: bool) -> Option<bool> {
        if succeeded {
            self.failures = 0;
            return std::mem::replace(&mut self.offline, false).then_some(true);
        }
        self.failures = self.failures.saturating_add(1);
        if self.failures < 3 || self.offline {
            return None;
        }
        self.offline = true;
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbeat_requires_three_failures_and_reports_one_recovery() {
        let mut health = HeartbeatHealth::default();
        assert_eq!(health.record(false), None);
        assert_eq!(health.record(false), None);
        assert_eq!(health.record(false), Some(false));
        assert_eq!(health.record(false), None);
        assert_eq!(health.record(true), Some(true));
        assert_eq!(health.record(true), None);
    }

    #[test]
    fn reconnecting_session_is_not_reported_as_available() {
        assert!(connection_available(&ConnectionState::Connected));
        assert!(!connection_available(&ConnectionState::Reconnecting {
            attempt: 1,
        }));
        assert!(!connection_available(&ConnectionState::Disconnected));
    }
}
