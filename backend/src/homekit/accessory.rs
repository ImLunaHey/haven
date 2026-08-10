use std::{collections::HashMap, sync::Arc, time::Duration};

use futures::StreamExt;
use hap_controller::{AccessoryHandle, CharValue, CharacteristicType};
use tokio::sync::{Mutex, mpsc};

use super::{
    CommandTarget, HomeKitError, HomeKitObservationBatch, HomeKitService,
    codec::{
        accessory_address, characteristic_text, command_key, observation, observation_from_value,
    },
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
        self.spawn_event_monitor(&mut handle, event_targets.clone());
        let handle = Arc::new(Mutex::new(handle));
        self.handles
            .write()
            .await
            .insert(accessory_id, handle.clone());
        self.spawn_poll_monitor(handle, poll_ids, event_targets);
        for batch in batches {
            let _ = self.observations.send(batch);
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

    fn spawn_event_monitor(&self, handle: &mut AccessoryHandle, targets: EventTargets) {
        let mut events = Box::pin(handle.events());
        let sender = self.observations.clone();
        tokio::spawn(async move {
            while let Some(event) = events.next().await {
                emit_observation(&sender, &targets, event.aid, event.iid, &event.value);
            }
        });
    }

    fn spawn_poll_monitor(
        &self,
        handle: Arc<Mutex<AccessoryHandle>>,
        poll_ids: Vec<(u64, u64)>,
        targets: EventTargets,
    ) {
        let sender = self.observations.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                match handle.lock().await.read_many(&poll_ids).await {
                    Ok(readings) => {
                        for ((aid, iid), value) in readings {
                            emit_observation(&sender, &targets, aid, iid, &value);
                        }
                    }
                    Err(error) => tracing::debug!(%error, "HomeKit heartbeat read failed"),
                }
            }
        });
    }
}

type EventTargets = HashMap<(u64, u64), (String, CapabilityKind, bool)>;

fn emit_observation(
    sender: &mpsc::UnboundedSender<HomeKitObservationBatch>,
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
    let _ = sender.send(HomeKitObservationBatch {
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
    });
}
