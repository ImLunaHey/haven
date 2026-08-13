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
        let changes = {
            let mut home = state.home.write().await;
            home.devices_mut()
                .filter_map(|device| reconcile_device_availability(device, now, timeout))
                .collect::<Vec<_>>()
        };
        if !changes.is_empty() {
            persist_platform_now(&state).await;
        }
        for change in changes {
            if let Some(capability_id) = change.presence_capability {
                let _ = crate::state_engine::apply_event(
                    &state,
                    change.device_id,
                    capability_id,
                    CapabilityValue::Boolean(false),
                    "ibeacon",
                )
                .await;
            }
            let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id: change.device_id,
                available: change.available,
                timestamp: now,
            });
            let source = if change.available {
                "availability_policy"
            } else {
                "availability_monitor"
            };
            record_availability_event(&state, change.device_id, change.available, source, now)
                .await;
            if !change.available {
                record_activity(
                    &state,
                    "system",
                    format!("{} is unavailable", change.name),
                    format!("No update arrived for {timeout} seconds."),
                    "Haven will reconnect automatically when the device reports again.".into(),
                )
                .await;
            }
        }
    }
}

struct AvailabilityChange {
    device_id: Uuid,
    name: String,
    available: bool,
    presence_capability: Option<Uuid>,
}

fn reconcile_device_availability(
    device: &mut crate::domain::Device,
    now: DateTime<Utc>,
    timeout_seconds: i64,
) -> Option<AvailabilityChange> {
    // Home services report health on provider-owned polling schedules.
    device.room_id?;
    let requires_fresh = requires_fresh_telemetry(device);
    let stale = requires_fresh
        && device.available
        && device
            .metadata
            .last_seen
            .is_some_and(|last_seen| is_device_stale(last_seen, now, timeout_seconds));
    let recover_passive = !requires_fresh && !device.available;
    if !stale && !recover_passive {
        return None;
    }
    device.available = recover_passive;
    Some(AvailabilityChange {
        device_id: device.id,
        name: device.name.clone(),
        available: recover_passive,
        presence_capability: stale.then(|| stale_presence_capability(device)).flatten(),
    })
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
    if device.metadata.integration.as_deref() == Some("virtual") {
        return false;
    }
    let passive_matter = device.metadata.protocol.as_deref() == Some("matter")
        && device.capabilities.iter().any(|capability| {
            matches!(
                capability.kind,
                crate::domain::CapabilityKind::Battery
                    | crate::domain::CapabilityKind::ButtonEvent
                    | crate::domain::CapabilityKind::DimmerEvent
            )
        });
    !passive_matter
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

    #[test]
    fn battery_powered_matter_devices_can_sleep_between_reports() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.metadata.integration = Some("matter".into());
        device.metadata.protocol = Some("matter".into());
        device.capabilities[0].kind = crate::domain::CapabilityKind::Battery;
        device.metadata.last_seen = Some(Utc::now() - Duration::hours(1));

        assert!(!requires_fresh_telemetry(&device));
    }

    #[test]
    fn event_only_matter_controllers_can_sleep_before_battery_is_reported() {
        for kind in [
            crate::domain::CapabilityKind::ButtonEvent,
            crate::domain::CapabilityKind::DimmerEvent,
        ] {
            let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
            device.metadata.integration = Some("matter".into());
            device.metadata.protocol = Some("matter".into());
            device.capabilities[0].kind = kind;
            device.metadata.last_seen = Some(Utc::now() - Duration::hours(1));

            assert!(!requires_fresh_telemetry(&device));
        }
    }

    #[test]
    fn availability_policy_recovers_sleepy_matter_devices_without_new_telemetry() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.available = false;
        device.metadata.integration = Some("matter".into());
        device.metadata.protocol = Some("matter".into());
        device.capabilities[0].kind = crate::domain::CapabilityKind::Battery;

        let change = reconcile_device_availability(&mut device, Utc::now(), 180)
            .expect("passive device recovery");

        assert!(device.available);
        assert!(change.available);
        assert_eq!(change.device_id, device.id);
        assert!(change.presence_capability.is_none());
    }

    #[test]
    fn home_services_keep_provider_owned_availability_between_polls() {
        let mut service = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        service.room_id = None;
        service.metadata.integration = Some("github".into());
        service.metadata.protocol = Some("github".into());
        service.metadata.last_seen = Some(Utc::now() - Duration::minutes(10));

        assert!(reconcile_device_availability(&mut service, Utc::now(), 180).is_none());
        assert!(service.available);

        service.available = false;
        assert!(reconcile_device_availability(&mut service, Utc::now(), 180).is_none());
        assert!(!service.available);
    }
}
