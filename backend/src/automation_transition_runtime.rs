use crate::{
    AppState,
    automation_conditions::conditions_match,
    automation_runtime::dispatch_automation,
    automation_trigger_policy::policy_trigger_candidate,
    domain::{Automation, AutomationTrigger, CapabilityValue},
};
use chrono::{DateTime, Duration, Utc};
use tokio::sync::mpsc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct StateTransition {
    pub(crate) capability_id: Uuid,
    pub(crate) previous: CapabilityValue,
    pub(crate) current: CapabilityValue,
}

pub(crate) async fn automation_engine(
    state: AppState,
    mut transitions: mpsc::UnboundedReceiver<StateTransition>,
) {
    while let Some(transition) = transitions.recv().await {
        evaluate_transition(
            &state,
            transition.capability_id,
            &transition.previous,
            &transition.current,
        )
        .await;
    }
}

async fn evaluate_transition(
    state: &AppState,
    capability_id: Uuid,
    previous: &CapabilityValue,
    current: &CapabilityValue,
) {
    let automations = state.automations.read().await.clone();
    for automation in automations {
        let candidate = {
            let mut memories = state.automation_trigger_memory.lock().await;
            let memory = memories.entry(automation.id).or_default();
            policy_trigger_candidate(&automation, capability_id, previous, current, memory)
        };
        let Some(candidate_token) = candidate else {
            continue;
        };
        let reason = transition_reason(&automation, previous, current);
        let state = state.clone();
        tokio::spawn(async move {
            confirm_and_dispatch(&state, automation, candidate_token, capability_id, reason).await;
        });
    }
}

fn transition_reason(
    automation: &Automation,
    previous: &CapabilityValue,
    current: &CapabilityValue,
) -> String {
    let held = if automation.policy.for_seconds > 0 {
        format!(
            " and remained there for {} seconds",
            automation.policy.for_seconds
        )
    } else {
        String::new()
    };
    format!(
        "Its monitored value changed from {} to {}{held}.",
        capability_value_label(previous),
        capability_value_label(current),
    )
}

async fn confirm_and_dispatch(
    state: &AppState,
    automation: Automation,
    candidate_token: Uuid,
    capability_id: Uuid,
    reason: String,
) {
    if automation.policy.for_seconds > 0
        && !confirm_held_trigger(state, &automation, candidate_token, capability_id).await
    {
        return;
    }
    if automation_in_cooldown(&automation, Utc::now())
        || !conditions_match(state, &automation.conditions).await
    {
        return;
    }
    dispatch_automation(state, &automation, "state_transition", &reason).await;
}

async fn confirm_held_trigger(
    state: &AppState,
    automation: &Automation,
    candidate_token: Uuid,
    capability_id: Uuid,
) -> bool {
    tokio::time::sleep(std::time::Duration::from_secs(
        automation.policy.for_seconds,
    ))
    .await;
    let mut memories = state.automation_trigger_memory.lock().await;
    let still_pending = memories
        .get(&automation.id)
        .is_some_and(|memory| memory.pending_token == Some(candidate_token));
    if !still_pending {
        return false;
    }
    drop(memories);
    if !trigger_is_currently_active(state, &automation.trigger, capability_id).await {
        return false;
    }
    memories = state.automation_trigger_memory.lock().await;
    if let Some(memory) = memories.get_mut(&automation.id) {
        memory.pending_token = None;
    }
    true
}

async fn trigger_is_currently_active(
    state: &AppState,
    trigger: &AutomationTrigger,
    capability_id: Uuid,
) -> bool {
    let current = state
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .find(|capability| capability.id == capability_id)
        .map(|capability| capability.value.clone());
    match (trigger, current) {
        (
            AutomationTrigger::NumericAbove {
                capability_id: expected,
                value,
            },
            Some(CapabilityValue::Number(current)),
        ) => *expected == capability_id && current > *value,
        (
            AutomationTrigger::NumericBelow {
                capability_id: expected,
                value,
            },
            Some(CapabilityValue::Number(current)),
        ) => *expected == capability_id && current < *value,
        (
            AutomationTrigger::BooleanBecameTrue {
                capability_id: expected,
            },
            Some(CapabilityValue::Boolean(current)),
        ) => *expected == capability_id && current,
        (
            AutomationTrigger::BooleanBecameFalse {
                capability_id: expected,
            },
            Some(CapabilityValue::Boolean(current)),
        ) => *expected == capability_id && !current,
        _ => false,
    }
}

fn capability_value_label(value: &CapabilityValue) -> String {
    match value {
        CapabilityValue::Number(value) => format!("{value:.1}"),
        CapabilityValue::Boolean(value) => value.to_string(),
        CapabilityValue::Text(value) => value.clone(),
        CapabilityValue::TextList(values) => values.join(", "),
        CapabilityValue::LightColors(colors) => format!("{} light zones", colors.len()),
        CapabilityValue::LightMatrix(matrix) => format!("{} light tiles", matrix.tiles.len()),
        CapabilityValue::LightingEffect(effect) => {
            format!("{:?} lighting effect", effect.mode).to_lowercase()
        }
        CapabilityValue::ButtonConfiguration(configuration) => format!(
            "button backlight with {} ms haptics",
            configuration.haptic_duration_ms
        ),
    }
}

pub(crate) fn automation_in_cooldown(automation: &Automation, now: DateTime<Utc>) -> bool {
    automation.last_run.is_some_and(|last_run| {
        now - last_run < Duration::seconds(automation.cooldown_seconds as i64)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AutomationPolicy, AutomationTrigger};

    #[test]
    fn recent_run_provides_loop_protection() {
        let now = Utc::now();
        let mut automation = Automation {
            id: Uuid::new_v4(),
            name: "Loop guard".into(),
            enabled: true,
            trigger: AutomationTrigger::Manual,
            conditions: vec![],
            actions: vec![],
            cooldown_seconds: 300,
            policy: AutomationPolicy::default(),
            last_run: Some(now - Duration::seconds(10)),
        };
        assert!(automation_in_cooldown(&automation, now));
        automation.last_run = Some(now - Duration::seconds(301));
        assert!(!automation_in_cooldown(&automation, now));
    }
}
