use uuid::Uuid;

use crate::domain::{
    Automation, AutomationAction, AutomationCondition, AutomationPolicy, AutomationTrigger,
    CapabilityKind, CapabilityValue, ComparisonOperator, Home, HouseholdMode, NotificationPriority,
};

struct AutomationTargets {
    bathroom_fan: (Uuid, Uuid),
    bathroom_humidity: Uuid,
    doorbell_event: Uuid,
    lounge_temperature: Uuid,
    outside_temperature: Uuid,
    vacuum: (Uuid, Uuid),
}

pub(super) fn build(home: &Home) -> Vec<Automation> {
    let Some(targets) = AutomationTargets::resolve(home) else {
        return Vec::new();
    };
    vec![
        bathroom_fan_on(&targets),
        bathroom_fan_off(&targets),
        doorbell_announcement(&targets),
        hot_lounge_advice(&targets),
        no_one_home(home, &targets),
    ]
}

impl AutomationTargets {
    fn resolve(home: &Home) -> Option<Self> {
        let bathroom_fan = find(home, "Bathroom", "Fan", CapabilityKind::Fan)?;
        let (_, bathroom_humidity) = find(home, "Bathroom", "Humidity", CapabilityKind::Humidity)?;
        let (_, doorbell_event) = find(home, "Lounge", "Doorbell", CapabilityKind::ButtonEvent)?;
        let (_, lounge_temperature) =
            find(home, "Lounge", "Temperature", CapabilityKind::Temperature)?;
        let (_, outside_temperature) =
            find(home, "Outside", "Temperature", CapabilityKind::Temperature)?;
        let vacuum = find(
            home,
            "Lounge",
            "Robot Cleaner",
            CapabilityKind::VacuumCommand,
        )?;
        Some(Self {
            bathroom_fan,
            bathroom_humidity,
            doorbell_event,
            lounge_temperature,
            outside_temperature,
            vacuum,
        })
    }
}

fn find(
    home: &Home,
    room_name: &str,
    device_name: &str,
    kind: CapabilityKind,
) -> Option<(Uuid, Uuid)> {
    let device = home
        .rooms
        .iter()
        .find(|room| room.name == room_name)?
        .devices
        .iter()
        .find(|device| device.name == device_name)?;
    let capability = device
        .capabilities
        .iter()
        .find(|capability| capability.kind == kind)?;
    Some((device.id, capability.id))
}

fn bathroom_fan_on(targets: &AutomationTargets) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: "Bathroom fan on high humidity".into(),
        enabled: true,
        trigger: AutomationTrigger::NumericAbove {
            capability_id: targets.bathroom_humidity,
            value: 70.0,
        },
        actions: vec![set_capability(
            targets.bathroom_fan,
            CapabilityValue::Boolean(true),
        )],
        conditions: vec![],
        cooldown_seconds: 300,
        policy: AutomationPolicy {
            for_seconds: 180,
            hysteresis: 3.0,
            ..AutomationPolicy::default()
        },
        last_run: None,
    }
}

fn bathroom_fan_off(targets: &AutomationTargets) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: "Bathroom fan after humidity clears".into(),
        enabled: true,
        trigger: AutomationTrigger::NumericBelow {
            capability_id: targets.bathroom_humidity,
            value: 60.0,
        },
        actions: vec![set_capability(
            targets.bathroom_fan,
            CapabilityValue::Boolean(false),
        )],
        conditions: vec![],
        cooldown_seconds: 300,
        policy: AutomationPolicy {
            for_seconds: 300,
            hysteresis: 3.0,
            ..AutomationPolicy::default()
        },
        last_run: None,
    }
}

fn doorbell_announcement(targets: &AutomationTargets) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: "Doorbell announcement".into(),
        enabled: true,
        trigger: AutomationTrigger::EventReceived {
            capability_id: targets.doorbell_event,
            value: Some("press".into()),
        },
        actions: vec![AutomationAction::CreateNotification {
            title: Some("Front door".into()),
            message: "Someone is at the front door.".into(),
            priority: Some(NotificationPriority::High),
        }],
        conditions: vec![],
        cooldown_seconds: 5,
        policy: AutomationPolicy::default(),
        last_run: None,
    }
}

fn hot_lounge_advice(targets: &AutomationTargets) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: "Hot lounge advice".into(),
        enabled: true,
        trigger: AutomationTrigger::NumericAbove {
            capability_id: targets.lounge_temperature,
            value: 24.0,
        },
        conditions: vec![AutomationCondition::CapabilityComparison {
            left_capability_id: targets.outside_temperature,
            operator: ComparisonOperator::LessThan,
            right_capability_id: targets.lounge_temperature,
            margin: 2.0,
        }],
        actions: vec![AutomationAction::CreateNotification {
            title: Some("Cooler outside".into()),
            message: "It's cooler outside. Consider opening the windows.".into(),
            priority: None,
        }],
        cooldown_seconds: 1_800,
        policy: AutomationPolicy {
            for_seconds: 300,
            hysteresis: 0.5,
            ..AutomationPolicy::default()
        },
        last_run: None,
    }
}

fn no_one_home(home: &Home, targets: &AutomationTargets) -> Automation {
    let mut actions = away_light_actions(home);
    actions.push(set_capability(
        targets.vacuum,
        CapabilityValue::Text("start".into()),
    ));
    Automation {
        id: Uuid::new_v4(),
        name: "No one home".into(),
        enabled: true,
        trigger: AutomationTrigger::HouseholdModeChanged {
            mode: HouseholdMode::Away,
        },
        conditions: vec![],
        actions,
        cooldown_seconds: 0,
        policy: AutomationPolicy::default(),
        last_run: None,
    }
}

fn away_light_actions(home: &Home) -> Vec<AutomationAction> {
    home.rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| device.name.contains("Light") || device.name.contains("Lamp"))
        .flat_map(|device| {
            device.capabilities.iter().filter_map(move |capability| {
                let value = match capability.kind {
                    CapabilityKind::Switch => CapabilityValue::Boolean(false),
                    CapabilityKind::Brightness => CapabilityValue::Number(0.0),
                    _ => return None,
                };
                Some(set_capability((device.id, capability.id), value))
            })
        })
        .collect()
}

fn set_capability(target: (Uuid, Uuid), value: CapabilityValue) -> AutomationAction {
    AutomationAction::SetCapability {
        device_id: target.0,
        capability_id: target.1,
        value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_automation_pack_with_non_recursive_away_routine() {
        let (home, _, _) = super::super::seed();
        let automations = build(&home);

        assert_eq!(automations.len(), 5);
        let away = automations
            .iter()
            .find(|automation| automation.name == "No one home")
            .unwrap();
        assert_eq!(away.cooldown_seconds, 0);
        assert!(!away.actions.is_empty());
    }
}
