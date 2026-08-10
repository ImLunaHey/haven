use crate::{
    AppState,
    automation_conditions::conditions_match,
    automation_runtime::dispatch_automation,
    automation_transition_runtime::automation_in_cooldown,
    domain::{AutomationTrigger, HouseholdMode},
};
use chrono::Utc;

pub(crate) async fn evaluate_household_mode_transition(
    state: &AppState,
    previous: &HouseholdMode,
    current: &HouseholdMode,
) {
    if previous == current {
        return;
    }
    let automations = state.automations.read().await.clone();
    for automation in automations.into_iter().filter(|automation| {
        trigger_matches(&automation.trigger, automation.enabled, previous, current)
    }) {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(state, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = state
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let state = state.clone();
        let reason = format!("Household mode changed from {previous:?} to {current:?}.");
        tokio::spawn(async move {
            dispatch_automation(&state, &automation, "household_mode", &reason).await;
        });
    }
}

fn trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    previous: &HouseholdMode,
    current: &HouseholdMode,
) -> bool {
    enabled
        && previous != current
        && matches!(
            trigger,
            AutomationTrigger::HouseholdModeChanged { mode } if mode == current
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_requested_mode_transitions_match() {
        let trigger = AutomationTrigger::HouseholdModeChanged {
            mode: HouseholdMode::Away,
        };
        assert!(trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Home,
            &HouseholdMode::Away,
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Night,
            &HouseholdMode::Home,
        ));
        assert!(!trigger_matches(
            &trigger,
            false,
            &HouseholdMode::Home,
            &HouseholdMode::Away,
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Away,
            &HouseholdMode::Away,
        ));
    }
}
