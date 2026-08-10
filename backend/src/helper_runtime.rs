use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityValue, HelperKind},
    helpers,
    state_engine::{apply_event, capability_values_equal},
};
use std::collections::HashMap;
use uuid::Uuid;

pub(crate) async fn helper_clock_engine(state: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));
    let mut seconds = 0_u64;
    loop {
        tick.tick().await;
        seconds = seconds.wrapping_add(1);
        let (scheduled, timers) = helper_clock_targets(&state, seconds.is_multiple_of(15)).await;
        for (device_id, capability_id, value) in scheduled {
            let _ = apply_event(&state, device_id, capability_id, value, "helper_clock").await;
        }
        for timer in timers {
            apply_timer_tick(&state, timer).await;
        }
    }
}

struct TimerTick {
    device_id: Uuid,
    state_id: Uuid,
    remaining_id: Uuid,
    remaining: f64,
    duration: f64,
}

async fn apply_timer_tick(state: &AppState, timer: TimerTick) {
    let (remaining, finished) = helpers::timer_step(timer.remaining, timer.duration);
    let _ = apply_event(
        state,
        timer.device_id,
        timer.remaining_id,
        CapabilityValue::Number(remaining),
        "timer",
    )
    .await;
    if finished {
        let _ = apply_event(
            state,
            timer.device_id,
            timer.state_id,
            CapabilityValue::Text("idle".into()),
            "timer",
        )
        .await;
    }
}

async fn helper_clock_targets(
    state: &AppState,
    refresh_scheduled: bool,
) -> (Vec<(Uuid, Uuid, CapabilityValue)>, Vec<TimerTick>) {
    let home = state.home.read().await;
    let current = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .map(|capability| (capability.id, capability.value.clone()))
        .collect::<HashMap<_, _>>();
    let mut scheduled = vec![];
    let mut timers = vec![];
    for device in home.rooms.iter().flat_map(|room| &room.devices) {
        let Some(definition) = device.metadata.helper.as_ref() else {
            continue;
        };
        if definition.kind == HelperKind::Timer {
            let state_capability = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Enumeration);
            let remaining_capability = definition.output_capability_id.and_then(|id| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == id)
            });
            if let (Some(state_capability), Some(remaining_capability)) =
                (state_capability, remaining_capability)
                && matches!(&state_capability.value, CapabilityValue::Text(value) if value == "active")
                && let Some(remaining) = remaining_capability.value.number()
            {
                timers.push(TimerTick {
                    device_id: device.id,
                    state_id: state_capability.id,
                    remaining_id: remaining_capability.id,
                    remaining,
                    duration: definition.lower.unwrap_or(300.0),
                });
            }
            continue;
        }
        if refresh_scheduled
            && matches!(
                definition.kind,
                HelperKind::TimesOfDay
                    | HelperKind::Workday
                    | HelperKind::Holiday
                    | HelperKind::Random
            )
            && let Some(capability) = definition
                .output_capability_id
                .and_then(|id| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| capability.id == id)
                })
                .or_else(|| device.capabilities.first())
            && let Some(value) = helpers::evaluate(definition, &current, &HashMap::new())
            && !capability_values_equal(&capability.value, &value)
        {
            scheduled.push((device.id, capability.id, value));
        }
    }
    (scheduled, timers)
}
