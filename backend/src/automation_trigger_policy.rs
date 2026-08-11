use crate::domain::{Automation, AutomationTrigger, CapabilityValue};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct AutomationTriggerMemory {
    pub(crate) initialized: bool,
    pub(crate) armed: bool,
    pub(crate) pending_token: Option<Uuid>,
}

pub(crate) fn policy_trigger_candidate(
    automation: &Automation,
    capability_id: Uuid,
    previous: &CapabilityValue,
    current: &CapabilityValue,
    memory: &mut AutomationTriggerMemory,
) -> Option<Uuid> {
    if !automation.enabled {
        return None;
    }
    let candidate = match &automation.trigger {
        AutomationTrigger::NumericAbove {
            capability_id: expected,
            value: threshold,
        } if *expected == capability_id => numeric_above_candidate(
            previous,
            current,
            *threshold,
            automation.policy.hysteresis,
            memory,
        )?,
        AutomationTrigger::NumericBelow {
            capability_id: expected,
            value: threshold,
        } if *expected == capability_id => numeric_below_candidate(
            previous,
            current,
            *threshold,
            automation.policy.hysteresis,
            memory,
        )?,
        AutomationTrigger::BooleanBecameTrue {
            capability_id: expected,
        } if *expected == capability_id => boolean_candidate(previous, current, true, memory),
        AutomationTrigger::BooleanBecameFalse {
            capability_id: expected,
        } if *expected == capability_id => boolean_candidate(previous, current, false, memory),
        _ => trigger_matches(
            &automation.trigger,
            automation.enabled,
            capability_id,
            previous,
            current,
        ),
    };
    memory.initialized = true;
    if !candidate {
        return None;
    }
    memory.armed = false;
    let token = Uuid::new_v4();
    memory.pending_token = (automation.policy.for_seconds > 0).then_some(token);
    Some(token)
}

fn numeric_above_candidate(
    previous: &CapabilityValue,
    current: &CapabilityValue,
    threshold: f64,
    hysteresis: f64,
    memory: &mut AutomationTriggerMemory,
) -> Option<bool> {
    let (previous, current) = (previous.number()?, current.number()?);
    if !memory.initialized {
        memory.initialized = true;
        memory.armed = previous <= threshold;
    }
    if current <= threshold - hysteresis {
        memory.armed = true;
    }
    if current <= threshold {
        memory.pending_token = None;
    }
    Some(current > threshold && memory.armed)
}

fn numeric_below_candidate(
    previous: &CapabilityValue,
    current: &CapabilityValue,
    threshold: f64,
    hysteresis: f64,
    memory: &mut AutomationTriggerMemory,
) -> Option<bool> {
    let (previous, current) = (previous.number()?, current.number()?);
    if !memory.initialized {
        memory.initialized = true;
        memory.armed = previous >= threshold;
    }
    if current >= threshold + hysteresis {
        memory.armed = true;
    }
    if current >= threshold {
        memory.pending_token = None;
    }
    Some(current < threshold && memory.armed)
}

fn boolean_candidate(
    previous: &CapabilityValue,
    current: &CapabilityValue,
    expected: bool,
    memory: &mut AutomationTriggerMemory,
) -> bool {
    if current.boolean() == Some(!expected) {
        memory.armed = true;
        memory.pending_token = None;
    }
    previous.boolean() == Some(!expected)
        && current.boolean() == Some(expected)
        && (!memory.initialized || memory.armed)
}

pub(crate) fn trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    capability_id: Uuid,
    previous: &CapabilityValue,
    value: &CapabilityValue,
) -> bool {
    if !enabled {
        return false;
    }
    match trigger {
        AutomationTrigger::CapabilityChanged { capability_id: id } => {
            *id == capability_id && previous != value
        }
        AutomationTrigger::NumericAbove {
            capability_id: id,
            value: threshold,
        } => {
            *id == capability_id
                && previous.number().is_some_and(|number| number <= *threshold)
                && value.number().is_some_and(|number| number > *threshold)
        }
        AutomationTrigger::NumericBelow {
            capability_id: id,
            value: threshold,
        } => {
            *id == capability_id
                && previous.number().is_some_and(|number| number >= *threshold)
                && value.number().is_some_and(|number| number < *threshold)
        }
        AutomationTrigger::BooleanBecameTrue { capability_id: id } => {
            *id == capability_id
                && previous.boolean() == Some(false)
                && value.boolean() == Some(true)
        }
        AutomationTrigger::BooleanBecameFalse { capability_id: id } => {
            *id == capability_id
                && previous.boolean() == Some(true)
                && value.boolean() == Some(false)
        }
        AutomationTrigger::EventReceived {
            capability_id: id,
            value: expected,
        } => *id == capability_id && event_value_matches(expected.as_deref(), value),
        AutomationTrigger::Time { .. }
        | AutomationTrigger::Manual
        | AutomationTrigger::HouseholdModeChanged { .. }
        | AutomationTrigger::CameraEvent { .. }
        | AutomationTrigger::MediaPlayback { .. } => false,
    }
}

fn event_value_matches(expected: Option<&str>, value: &CapabilityValue) -> bool {
    let CapabilityValue::Text(actual) = value else {
        return false;
    };
    expected.is_none_or(|expected| {
        expected
            .strip_suffix('*')
            .map_or(actual == expected, |prefix| actual.starts_with(prefix))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AutomationAction, AutomationPolicy};

    fn automation(enabled: bool) -> Automation {
        let id = Uuid::new_v4();
        Automation {
            id,
            name: "Humidity fan".into(),
            enabled,
            trigger: AutomationTrigger::NumericAbove {
                capability_id: id,
                value: 70.0,
            },
            actions: vec![AutomationAction::SetCapability {
                device_id: Uuid::new_v4(),
                capability_id: Uuid::new_v4(),
                value: CapabilityValue::Boolean(true),
            }],
            conditions: vec![],
            cooldown_seconds: 300,
            policy: AutomationPolicy::default(),
            last_run: None,
        }
    }

    #[test]
    fn hysteresis_requires_a_real_reset_before_threshold_retriggers() {
        let mut automation = automation(true);
        automation.policy.hysteresis = 2.0;
        automation.policy.for_seconds = 30;
        let capability_id = automation.id;
        let mut memory = AutomationTriggerMemory::default();

        assert!(candidate(
            &automation,
            capability_id,
            69.0,
            71.0,
            &mut memory
        ));
        assert!(!candidate(
            &automation,
            capability_id,
            71.0,
            69.0,
            &mut memory
        ));
        assert!(!candidate(
            &automation,
            capability_id,
            69.0,
            71.0,
            &mut memory
        ));
        assert!(!candidate(
            &automation,
            capability_id,
            71.0,
            67.0,
            &mut memory
        ));
        assert!(candidate(
            &automation,
            capability_id,
            67.0,
            71.0,
            &mut memory
        ));
    }

    fn candidate(
        automation: &Automation,
        capability_id: Uuid,
        previous: f64,
        current: f64,
        memory: &mut AutomationTriggerMemory,
    ) -> bool {
        policy_trigger_candidate(
            automation,
            capability_id,
            &CapabilityValue::Number(previous),
            &CapabilityValue::Number(current),
            memory,
        )
        .is_some()
    }

    #[test]
    fn threshold_requires_a_real_crossing() {
        let automation = automation(true);
        assert!(trigger_matches(
            &automation.trigger,
            true,
            automation.id,
            &CapabilityValue::Number(69.0),
            &CapabilityValue::Number(71.0),
        ));
        assert!(!trigger_matches(
            &automation.trigger,
            true,
            automation.id,
            &CapabilityValue::Number(71.0),
            &CapabilityValue::Number(72.0),
        ));
    }

    #[test]
    fn disabled_or_unrelated_automations_do_not_match() {
        let automation = automation(false);
        assert!(!trigger_matches(
            &automation.trigger,
            automation.enabled,
            automation.id,
            &CapabilityValue::Number(60.0),
            &CapabilityValue::Number(80.0),
        ));
        assert!(!trigger_matches(
            &automation.trigger,
            true,
            Uuid::new_v4(),
            &CapabilityValue::Number(60.0),
            &CapabilityValue::Number(80.0),
        ));
    }

    #[test]
    fn boolean_edges_only_fire_on_the_requested_transition() {
        let id = Uuid::new_v4();
        let trigger = AutomationTrigger::BooleanBecameTrue { capability_id: id };
        assert!(trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Boolean(false),
            &CapabilityValue::Boolean(true),
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Boolean(true),
            &CapabilityValue::Boolean(true),
        ));
    }

    #[test]
    fn repeated_device_events_trigger_every_time() {
        let id = Uuid::new_v4();
        let trigger = AutomationTrigger::EventReceived {
            capability_id: id,
            value: Some("double_press".into()),
        };
        assert!(trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Text("double_press".into()),
            &CapabilityValue::Text("double_press".into()),
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Text("double_press".into()),
            &CapabilityValue::Text("long_press".into()),
        ));
    }

    #[test]
    fn rotary_event_patterns_match_direction_without_losing_tick_count() {
        let id = Uuid::new_v4();
        let clockwise = AutomationTrigger::EventReceived {
            capability_id: id,
            value: Some("clockwise_*".into()),
        };

        assert!(trigger_matches(
            &clockwise,
            true,
            id,
            &CapabilityValue::Text("clockwise_2".into()),
            &CapabilityValue::Text("clockwise_14".into()),
        ));
        assert!(!trigger_matches(
            &clockwise,
            true,
            id,
            &CapabilityValue::Text("clockwise_2".into()),
            &CapabilityValue::Text("counterclockwise_14".into()),
        ));
    }
}
