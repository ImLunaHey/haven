use crate::availability_runtime::record_availability_event;
use crate::state_engine::apply_event;
use crate::*;

pub(crate) async fn zigbee_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zigbee::ObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        let name = batch
            .address
            .strip_prefix("zigbee:")
            .and_then(|address| address.rsplit(':').next())
            .map_or_else(
                || "Zigbee device".to_owned(),
                |suffix| format!("Zigbee device {suffix}"),
            );
        ingest_observations(
            &state,
            &batch.address,
            &name,
            "zigbee",
            batch.rssi,
            batch.observations,
        )
        .await;
    }
}

pub(crate) async fn matter_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<matter::MatterObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "matter",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

pub(crate) async fn homekit_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<homekit::HomeKitObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "homekit",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

pub(crate) async fn zwave_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zwave::ZWaveObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "zwave",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

pub(crate) async fn ingest_observations(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    observations: Vec<integrations::ObservedCapability>,
) {
    ingest_observations_with_metadata(s, address, name, protocol, rssi, None, None, observations)
        .await;
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn ingest_observations_with_metadata(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    manufacturer: Option<String>,
    model: Option<String>,
    observations: Vec<integrations::ObservedCapability>,
) {
    let target = {
        let mut home = s.home.write().await;
        home.rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .map(|device| {
                let recovered = !device.available;
                device.available = true;
                device.metadata.last_seen = Some(Utc::now());
                let (added_capabilities, targets) =
                    reconcile_device_observations(device, &observations);
                (device.id, recovered, added_capabilities, targets)
            })
    };
    if let Some((device_id, recovered, added_capabilities, targets)) = target {
        if recovered {
            let timestamp = Utc::now();
            let _ = s.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id,
                available: true,
                timestamp,
            });
            record_availability_event(s, device_id, true, protocol, timestamp).await;
        }
        for (device, capability, value) in targets {
            let _ = apply_event(s, device, capability, value, protocol).await;
        }
        if added_capabilities {
            let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
        }
    } else {
        record_discovery(
            s,
            integrations::DiscoveredDevice {
                address: address.into(),
                name: name.replace('_', " "),
                protocol: protocol.into(),
                manufacturer,
                model,
                last_seen: Utc::now(),
                rssi,
                observations,
            },
        )
        .await;
    }
}
