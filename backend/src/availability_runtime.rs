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
                    let stale = device.available
                        && device
                            .metadata
                            .last_seen
                            .is_some_and(|last_seen| is_device_stale(last_seen, now, timeout));
                    if stale {
                        device.available = false;
                        Some((device.id, device.name.clone()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        if !unavailable.is_empty() {
            persist_platform_now(&state).await;
        }
        for (device_id, name) in unavailable {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_devices_only_expire_after_the_hot_reloadable_timeout() {
        let now = Utc::now();
        assert!(!is_device_stale(now - Duration::seconds(179), now, 180));
        assert!(is_device_stale(now - Duration::seconds(181), now, 180));
    }
}
