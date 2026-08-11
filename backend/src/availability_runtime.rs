use crate::{
    AppState,
    activity_runtime::record_activity,
    automation_runs::persist_platform_now,
    domain::{CapabilityValue, DeviceTimelineEvent, RealtimeEvent},
    state_engine::persist_device_timeline,
};
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

pub(crate) async fn availability_monitor(state: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(10));
    loop {
        tick.tick().await;
        let now = Utc::now();
        let timeout = state.config.load().devices.availability_timeout_seconds;
        let unavailable = {
            let mut home = state.home.write().await;
            home.rooms
                .iter_mut()
                .flat_map(|room| &mut room.devices)
                .filter_map(|device| {
                    let stale = requires_fresh_telemetry(device)
                        && device.available
                        && device
                            .metadata
                            .last_seen
                            .is_some_and(|last_seen| is_device_stale(last_seen, now, timeout));
                    if stale {
                        device.available = false;
                        let presence_capability = stale_presence_capability(device);
                        Some((device.id, device.name.clone(), presence_capability))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        if !unavailable.is_empty() {
            persist_platform_now(&state).await;
        }
        for (device_id, name, presence_capability) in unavailable {
            if let Some(capability_id) = presence_capability {
                let _ = crate::state_engine::apply_event(
                    &state,
                    device_id,
                    capability_id,
                    CapabilityValue::Boolean(false),
                    "ibeacon",
                )
                .await;
            }
            let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id,
                available: false,
                timestamp: now,
            });
            record_availability_event(&state, device_id, false, "availability_monitor", now).await;
            record_activity(
                &state,
                "system",
                format!("{name} is unavailable"),
                format!("No update arrived for {timeout} seconds."),
                "Haven will reconnect automatically when the device reports again.".into(),
            )
            .await;
        }
    }
}

pub(crate) async fn record_availability_event(
    state: &AppState,
    device_id: Uuid,
    available: bool,
    source: &str,
    timestamp: DateTime<Utc>,
) {
    persist_device_timeline(
        state,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id,
            event_type: "device_availability_changed".into(),
            capability_id: None,
            capability_name: None,
            value: Some(CapabilityValue::Boolean(available)),
            source: source.into(),
            timestamp,
        },
    )
    .await;
}

fn is_device_stale(last_seen: DateTime<Utc>, now: DateTime<Utc>, timeout_seconds: i64) -> bool {
    now - last_seen > Duration::seconds(timeout_seconds)
}

pub(crate) fn requires_fresh_telemetry(device: &crate::domain::Device) -> bool {
    device.metadata.integration.as_deref() != Some("virtual")
}

fn stale_presence_capability(device: &crate::domain::Device) -> Option<Uuid> {
    (device.metadata.protocol.as_deref() == Some("ibeacon"))
        .then(|| {
            device
                .capabilities
                .iter()
                .find(|capability| capability.kind == crate::domain::CapabilityKind::Presence)
                .map(|capability| capability.id)
        })
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_devices_only_expire_after_the_hot_reloadable_timeout() {
        let now = Utc::now();
        assert!(!is_device_stale(now - Duration::seconds(179), now, 180));
        assert!(is_device_stale(now - Duration::seconds(181), now, 180));
    }

    #[test]
    fn only_ibeacon_expiry_emits_a_false_presence_transition() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.metadata.protocol = Some("ibeacon".into());
        device.capabilities[0].kind = crate::domain::CapabilityKind::Presence;
        assert_eq!(
            stale_presence_capability(&device),
            Some(device.capabilities[0].id)
        );

        device.metadata.protocol = Some("bthome_v2".into());
        assert_eq!(stale_presence_capability(&device), None);
    }

    #[test]
    fn virtual_devices_remain_available_without_a_transport_heartbeat() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.metadata.integration = Some("virtual".into());
        device.metadata.last_seen = Some(Utc::now() - Duration::hours(1));

        assert!(!requires_fresh_telemetry(&device));
        assert!(is_device_stale(
            device.metadata.last_seen.expect("last seen"),
            Utc::now(),
            180,
        ));

        device.metadata.integration = Some("lifx".into());
        assert!(requires_fresh_telemetry(&device));
    }
}
