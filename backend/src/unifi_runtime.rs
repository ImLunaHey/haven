use crate::{
    AppState,
    activity_runtime::record_activity,
    automation_runs::persist_platform_now,
    availability_runtime::record_availability_event,
    camera_event_runtime::reconcile_camera_events,
    domain::{
        ActivityEntry, CapabilityKind, CapabilityValue, Home, NetworkOverview,
        ProtectManagementAccess, RealtimeEvent,
    },
    energy::PoeEnergyLoad,
    integrations::unifi::PoeReading,
    state_engine::apply_event,
    unifi_snapshot::{UnifiSnapshot, fetch_shared_snapshot},
};
use chrono::{DateTime, Utc};
use std::collections::{HashSet, VecDeque};
use uuid::Uuid;

pub(crate) async fn unifi_adapter(state: AppState) {
    loop {
        let config = state.config.load().unifi.clone();
        if !config.enabled {
            disable_unifi(&state).await;
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        match fetch_shared_snapshot(&state, &config).await {
            Ok(snapshot) => apply_snapshot(&state, snapshot).await,
            Err(error) => mark_unifi_error(&state, error).await,
        }
        tokio::time::sleep(std::time::Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn disable_unifi(state: &AppState) {
    *state.unifi_status.write().await = "disabled".into();
    *state.protect_status.write().await = "disabled".into();
    *state.protect_management_access.write().await = ProtectManagementAccess::Unknown;
    state.network.write().await.status = "disabled".into();
    let mut poe_loads = state.poe_loads.write().await;
    clear_unavailable_poe_loads(&mut poe_loads);
    drop(poe_loads);
    mark_unobserved_claimed_poe_devices(state, &HashSet::new(), "unifi_disabled").await;
}

async fn apply_snapshot(state: &AppState, snapshot: UnifiSnapshot) {
    *state.unifi_status.write().await = "connected".into();
    *state.protect_status.write().await = snapshot.protect_status;
    *state.protect_management_access.write().await = snapshot.protect_management_access;
    let observed_addresses = snapshot
        .readings
        .iter()
        .map(PoeReading::address)
        .collect::<HashSet<_>>();
    mark_unobserved_claimed_poe_devices(state, &observed_addresses, "unifi_snapshot").await;
    let network = snapshot.network;
    let poe_loads = {
        let home = state.home.read().await;
        build_poe_energy_loads(&home, &network, &snapshot.readings)
    };
    *state.network.write().await = network;
    *state.poe_loads.write().await = poe_loads;
    let _ = state.tx.send(RealtimeEvent::NetworkChanged);
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != "unifi");
    for reading in &snapshot.readings {
        update_claimed_unifi_power(state, reading).await;
    }
    let cameras_changed = *state.cameras.read().await != snapshot.cameras;
    *state.cameras.write().await = snapshot.cameras;
    if cameras_changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
    reconcile_camera_events(state, snapshot.camera_events).await;
}

async fn mark_unifi_error(state: &AppState, error: anyhow::Error) {
    *state.unifi_status.write().await = "error".into();
    *state.protect_status.write().await = "unavailable".into();
    let mut network = state.network.write().await;
    network.status = "error".into();
    network.generated_at = Utc::now();
    drop(network);
    let mut poe_loads = state.poe_loads.write().await;
    clear_unavailable_poe_loads(&mut poe_loads);
    drop(poe_loads);
    mark_unobserved_claimed_poe_devices(state, &HashSet::new(), "unifi_unavailable").await;
    tracing::warn!(%error, "UniFi network polling failed");
}

fn clear_unavailable_poe_loads(loads: &mut Vec<PoeEnergyLoad>) {
    loads.clear();
}

async fn mark_unobserved_claimed_poe_devices(
    state: &AppState,
    observed_addresses: &HashSet<String>,
    source: &str,
) {
    let timestamp = Utc::now();
    let unavailable = {
        let mut home = state.home.write().await;
        mark_unobserved_claimed_poe_devices_in_home(&mut home, observed_addresses)
    };
    if unavailable.is_empty() {
        return;
    }
    persist_platform_now(state).await;
    for device_id in unavailable {
        let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
            device_id,
            available: false,
            timestamp,
        });
        record_availability_event(state, device_id, false, source, timestamp).await;
    }
}

fn mark_unobserved_claimed_poe_devices_in_home(
    home: &mut Home,
    observed_addresses: &HashSet<String>,
) -> Vec<Uuid> {
    home.rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .filter(|device| device.metadata.integration.as_deref() == Some("unifi"))
        .filter(|device| {
            device
                .metadata
                .address
                .as_ref()
                .is_some_and(|address| !observed_addresses.contains(address))
        })
        .filter_map(|device| {
            device.available.then(|| {
                device.available = false;
                device.id
            })
        })
        .collect()
}

async fn update_claimed_unifi_power(state: &AppState, reading: &PoeReading) {
    let address = reading.address();
    let timestamp = Utc::now();
    let target = {
        let mut home = state.home.write().await;
        refresh_claimed_unifi_heartbeat(&mut home, &address, timestamp)
    };
    if let Some((device_id, capability_id, recovered, device_name)) = target {
        clear_resolved_unavailable_activity(state, &device_name).await;
        if recovered {
            publish_recovery(state, device_id, &device_name, timestamp).await;
        }
        if let Some(capability_id) = capability_id {
            let _ = apply_event(
                state,
                device_id,
                capability_id,
                CapabilityValue::Number(reading.power_w),
                "unifi",
            )
            .await;
        }
    }
}

async fn publish_recovery(
    state: &AppState,
    device_id: Uuid,
    device_name: &str,
    timestamp: DateTime<Utc>,
) {
    let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
        device_id,
        available: true,
        timestamp,
    });
    record_availability_event(state, device_id, true, "unifi", timestamp).await;
    record_activity(
        state,
        "system",
        format!("{device_name} is available again"),
        "A fresh UniFi telemetry update arrived.".into(),
        "Live power monitoring has resumed.".into(),
    )
    .await;
}

async fn clear_resolved_unavailable_activity(state: &AppState, device_name: &str) {
    let mut activity = state.activity.write().await;
    remove_resolved_unavailable_activity(&mut activity, device_name);
}

fn remove_resolved_unavailable_activity(activity: &mut VecDeque<ActivityEntry>, device_name: &str) {
    let unavailable_title = format!("{device_name} is unavailable");
    activity.retain(|entry| entry.title != unavailable_title);
}

fn refresh_claimed_unifi_heartbeat(
    home: &mut Home,
    address: &str,
    timestamp: DateTime<Utc>,
) -> Option<(Uuid, Option<Uuid>, bool, String)> {
    home.rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .find(|device| device.metadata.address.as_deref() == Some(address))
        .map(|device| {
            let recovered = !device.available;
            device.available = true;
            device.metadata.last_seen = Some(timestamp);
            let capability_id = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Power)
                .map(|capability| capability.id);
            (device.id, capability_id, recovered, device.name.clone())
        })
}

fn build_poe_energy_loads(
    home: &Home,
    network: &NetworkOverview,
    readings: &[PoeReading],
) -> Vec<PoeEnergyLoad> {
    let room = home
        .rooms
        .iter()
        .find(|room| room.name.eq_ignore_ascii_case("lounge"))
        .or_else(|| {
            home.rooms
                .iter()
                .find(|room| !room.name.eq_ignore_ascii_case("outside"))
        });
    let Some(room) = room else {
        return vec![];
    };
    readings
        .iter()
        .filter(|reading| reading.power_w > 0.05)
        .map(|reading| {
            let name = network
                .devices
                .iter()
                .find(|device| normalize_unifi_identity(&device.id) == reading.switch_id)
                .and_then(|device| {
                    device
                        .ports
                        .iter()
                        .find(|port| port.index == reading.port_index)
                })
                .and_then(|port| port.client_name.clone())
                .unwrap_or_else(|| reading.name.clone());
            let address = reading.address();
            PoeEnergyLoad {
                id: Uuid::new_v5(&Uuid::NAMESPACE_URL, address.as_bytes()),
                address,
                name,
                power_w: reading.power_w,
                room_id: room.id,
                room_name: room.name.clone(),
            }
        })
        .collect()
}

fn normalize_unifi_identity(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::*, seed};
    use chrono::TimeZone;

    #[test]
    fn claimed_power_refreshes_availability_heartbeat() {
        let mut home = seed::seed().0;
        let device = &mut home.rooms[0].devices[0];
        let device_id = device.id;
        let power_id = Uuid::new_v4();
        device.available = false;
        device.metadata.address = Some("unifi-poe:switch:1".into());
        device.metadata.last_seen = Utc.with_ymd_and_hms(2026, 8, 9, 10, 0, 0).single();
        device.capabilities.push(Capability {
            id: power_id,
            kind: CapabilityKind::Power,
            name: "Power".into(),
            writable: false,
            unit: Some("W".into()),
            value: CapabilityValue::Number(2.1),
            state_class: Some(CapabilityStateClass::Measurement),
            options: vec![],
            constraints: None,
        });
        let observed_at = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");

        let target = refresh_claimed_unifi_heartbeat(&mut home, "unifi-poe:switch:1", observed_at)
            .expect("claimed UniFi port");
        assert_eq!(target.0, device_id);
        assert_eq!(target.1, Some(power_id));
        assert!(target.2);
        assert!(home.rooms[0].devices[0].available);
        assert_eq!(
            home.rooms[0].devices[0].metadata.last_seen,
            Some(observed_at)
        );
    }

    #[test]
    fn recovery_clears_only_its_resolved_activity() {
        let entry = |title: &str| ActivityEntry {
            id: Uuid::new_v4(),
            kind: "system".into(),
            title: title.into(),
            reason: "No update arrived for 180 seconds.".into(),
            outcome: "Waiting for a fresh reading.".into(),
            created_at: Utc::now(),
        };
        let mut activity = VecDeque::from([
            entry("UniFi PoE · Port 1 is unavailable"),
            entry("UniFi PoE · Port 6 is unavailable"),
            entry("Movie Night activated"),
        ]);
        remove_resolved_unavailable_activity(&mut activity, "UniFi PoE · Port 1");
        assert_eq!(activity.len(), 2);
        assert!(
            activity
                .iter()
                .all(|entry| entry.title != "UniFi PoE · Port 1 is unavailable")
        );
    }

    #[test]
    fn a_missing_controller_snapshot_has_no_recordable_poe_value() {
        let mut loads = vec![PoeEnergyLoad {
            id: Uuid::new_v4(),
            address: "unifi-poe:switch:1".into(),
            name: "Access point".into(),
            power_w: 7.5,
            room_id: Uuid::new_v4(),
            room_name: "Office".into(),
        }];

        clear_unavailable_poe_loads(&mut loads);

        assert!(loads.is_empty());
    }

    #[test]
    fn a_claimed_poe_device_missing_from_a_snapshot_becomes_unavailable() {
        let mut home = seed::seed().0;
        let device = &mut home.rooms[0].devices[0];
        device.available = true;
        device.metadata.integration = Some("unifi".into());
        device.metadata.address = Some("unifi-poe:switch:1".into());
        let device_id = device.id;

        let changed = mark_unobserved_claimed_poe_devices_in_home(&mut home, &HashSet::new());

        assert_eq!(changed, vec![device_id]);
        assert!(!home.rooms[0].devices[0].available);
        assert!(mark_unobserved_claimed_poe_devices_in_home(&mut home, &HashSet::new()).is_empty());
    }
}
