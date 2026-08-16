use crate::automation_runs::persist_platform_now;
use crate::availability_runtime::record_availability_event;
use crate::state_engine::apply_event;
use crate::*;

pub(crate) async fn zigbee_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zigbee::RuntimeEvent>,
) {
    while let Some(event) = receiver.recv().await {
        match event {
            zigbee::RuntimeEvent::Observations(batch) => {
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
            zigbee::RuntimeEvent::Availability { address, available } => {
                ingest_availability(&state, &address, available, "zigbee").await;
            }
        }
    }
}

pub(crate) async fn matter_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<matter::MatterRuntimeEvent>,
) {
    while let Some(event) = receiver.recv().await {
        match event {
            matter::MatterRuntimeEvent::Observations(batch) => {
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
            matter::MatterRuntimeEvent::Availability { address, available } => {
                ingest_availability(&state, &address, available, "matter").await;
            }
        }
    }
}

pub(crate) async fn homekit_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<homekit::HomeKitRuntimeEvent>,
) {
    while let Some(event) = receiver.recv().await {
        match event {
            homekit::HomeKitRuntimeEvent::Observations(batch) => {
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
            homekit::HomeKitRuntimeEvent::Availability { address, available } => {
                ingest_availability(&state, &address, available, "homekit").await;
            }
        }
    }
}

pub(crate) async fn zwave_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zwave::ZWaveRuntimeEvent>,
) {
    while let Some(event) = receiver.recv().await {
        match event {
            zwave::ZWaveRuntimeEvent::Observations(batch) => {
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
            zwave::ZWaveRuntimeEvent::Availability { address, available } => {
                ingest_availability(&state, &address, available, "zwave").await;
            }
        }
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
    ingest_scoped_observations_with_metadata(
        s,
        address,
        name,
        protocol,
        rssi,
        manufacturer,
        model,
        observations,
        integrations::DiscoveryScope::Room,
        None,
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn ingest_provider_observations_with_metadata(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    manufacturer: Option<String>,
    model: Option<String>,
    provider: domain::ProviderDeviceMetadata,
    observations: Vec<integrations::ObservedCapability>,
) {
    ingest_scoped_observations_with_metadata(
        s,
        address,
        name,
        protocol,
        None,
        manufacturer,
        model,
        observations,
        integrations::DiscoveryScope::Room,
        Some(provider),
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn ingest_home_observations_with_metadata(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    manufacturer: Option<String>,
    model: Option<String>,
    observations: Vec<integrations::ObservedCapability>,
) {
    ingest_scoped_observations_with_metadata(
        s,
        address,
        name,
        protocol,
        rssi,
        manufacturer,
        model,
        observations,
        integrations::DiscoveryScope::Home,
        None,
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
async fn ingest_scoped_observations_with_metadata(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    manufacturer: Option<String>,
    model: Option<String>,
    observations: Vec<integrations::ObservedCapability>,
    scope: integrations::DiscoveryScope,
    provider: Option<domain::ProviderDeviceMetadata>,
) {
    let target = {
        let mut home = s.home.write().await;
        home.devices_mut()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .map(|device| {
                let recovered = update_device_availability(device, true, Utc::now());
                let provider_changed = provider
                    .as_ref()
                    .is_some_and(|provider| device.metadata.provider.as_ref() != Some(provider));
                if let Some(provider) = provider.clone() {
                    device.metadata.provider = Some(provider);
                }
                let (added_capabilities, targets) =
                    reconcile_device_observations(device, &observations);
                (
                    device.id,
                    recovered,
                    added_capabilities,
                    provider_changed,
                    targets,
                )
            })
    };
    if let Some((device_id, recovered, added_capabilities, provider_changed, targets)) = target {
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
        if provider_changed {
            persist_platform_now(s).await;
        }
        if added_capabilities || provider_changed {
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
                scope,
                provider,
            },
        )
        .await;
    }
}

pub(crate) async fn ingest_availability(
    state: &AppState,
    address: &str,
    available: bool,
    source: &str,
) {
    let timestamp = Utc::now();
    let transition = {
        let mut home = state.home.write().await;
        home.devices_mut()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .and_then(|device| {
                if !accepts_availability_event(device, available) {
                    return None;
                }
                update_device_availability(device, available, timestamp).then_some(device.id)
            })
    };
    let Some(device_id) = transition else {
        return;
    };
    persist_platform_now(state).await;
    let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
        device_id,
        available,
        timestamp,
    });
    record_availability_event(state, device_id, available, source, timestamp).await;
}

fn accepts_availability_event(device: &Device, available: bool) -> bool {
    available || crate::availability_runtime::requires_fresh_telemetry(device)
}

fn update_device_availability(
    device: &mut Device,
    available: bool,
    timestamp: chrono::DateTime<Utc>,
) -> bool {
    let changed = device.available != available;
    device.available = available;
    if available {
        device.metadata.last_seen = Some(timestamp);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_transitions_update_last_seen_without_duplicate_events() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        let offline_at = Utc::now();
        assert!(update_device_availability(&mut device, false, offline_at));
        assert!(!device.available);
        assert!(!update_device_availability(&mut device, false, offline_at));

        let recovered_at = offline_at + chrono::Duration::seconds(5);
        assert!(update_device_availability(&mut device, true, recovered_at));
        assert!(device.available);
        assert_eq!(device.metadata.last_seen, Some(recovered_at));
        assert!(!update_device_availability(&mut device, true, recovered_at));
    }

    #[test]
    fn sleepy_matter_policy_rejects_transport_disconnects() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.metadata.integration = Some("matter".into());
        device.metadata.protocol = Some("matter".into());
        device.capabilities[0].kind = CapabilityKind::Battery;

        assert!(!crate::availability_runtime::requires_fresh_telemetry(
            &device
        ));
        assert!(!accepts_availability_event(&device, false));
        assert!(accepts_availability_event(&device, true));
        assert!(device.available);
    }
}
