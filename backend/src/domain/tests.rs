use super::*;
#[test]
fn typed_values_only_expose_matching_kind() {
    assert_eq!(CapabilityValue::Number(2.0).number(), Some(2.0));
    assert_eq!(CapabilityValue::Boolean(true).number(), None);
}

#[test]
fn automation_policy_is_required_in_serialized_rules() {
    let document = serde_json::json!({
        "id": Uuid::new_v4(),
        "name": "New rule",
        "enabled": true,
        "trigger": { "type": "manual" },
        "conditions": [],
        "actions": [{ "type": "log_event", "message": "done" }],
        "cooldown_seconds": 0,
        "last_run": null
    });

    assert!(serde_json::from_value::<Automation>(document).is_err());
}

#[test]
fn automation_cooldown_is_required_in_serialized_rules() {
    let document = serde_json::json!({
        "id": Uuid::new_v4(),
        "name": "New rule",
        "enabled": true,
        "trigger": { "type": "manual" },
        "conditions": [],
        "actions": [{ "type": "log_event", "message": "done" }],
        "policy": {
            "for_seconds": 0,
            "hysteresis": 0.0,
            "execution_mode": "single",
            "max_runtime_seconds": 300,
            "retry_attempts": 0,
            "retry_delay_seconds": 5
        },
        "last_run": null
    });

    assert!(serde_json::from_value::<Automation>(document).is_err());
}

#[test]
fn capability_constraints_reject_wrong_types_and_ranges() {
    let capability = Capability {
        id: Uuid::new_v4(),
        kind: CapabilityKind::CoverPosition,
        name: "Position".into(),
        writable: true,
        unit: Some("%".into()),
        value: CapabilityValue::Number(50.0),
        state_class: None,
        options: vec![],
        constraints: None,
    };
    assert!(capability.accepts(&CapabilityValue::Number(100.0)));
    assert!(!capability.accepts(&CapabilityValue::Number(101.0)));
    assert!(!capability.accepts(&CapabilityValue::Boolean(true)));

    let color_temperature = Capability {
        kind: CapabilityKind::ColorTemperature,
        name: "White temperature".into(),
        unit: Some("mired".into()),
        value: CapabilityValue::Number(250.0),
        ..capability.clone()
    };
    assert!(color_temperature.accepts(&CapabilityValue::Number(153.0)));
    assert!(color_temperature.accepts(&CapabilityValue::Number(500.0)));
    assert!(!color_temperature.accepts(&CapabilityValue::Number(501.0)));

    let constrained_number = Capability {
        kind: CapabilityKind::Count,
        name: "Level".into(),
        unit: None,
        value: CapabilityValue::Number(2.5),
        constraints: Some(CapabilityConstraints {
            minimum: Some(0.0),
            maximum: Some(10.0),
            step: Some(0.5),
            ..CapabilityConstraints::default()
        }),
        ..capability.clone()
    };
    assert!(constrained_number.accepts(&CapabilityValue::Number(7.5)));
    assert!(!constrained_number.accepts(&CapabilityValue::Number(7.2)));
    assert!(!constrained_number.accepts(&CapabilityValue::Number(-0.5)));

    let constrained_text = Capability {
        kind: CapabilityKind::Text,
        name: "Code".into(),
        unit: None,
        value: CapabilityValue::Text("AB12".into()),
        constraints: Some(CapabilityConstraints {
            minimum_length: Some(4),
            maximum_length: Some(6),
            pattern: Some("^[A-Z]{2}[0-9]{2,4}$".into()),
            ..CapabilityConstraints::default()
        }),
        ..capability
    };
    assert!(constrained_text.accepts(&CapabilityValue::Text("XY123".into())));
    assert!(!constrained_text.accepts(&CapabilityValue::Text("xy123".into())));
    assert!(!constrained_text.accepts(&CapabilityValue::Text("AB1".into())));
}

#[test]
fn cleaner_area_capability_accepts_only_unique_known_areas() {
    let capability = Capability {
        id: Uuid::new_v4(),
        kind: CapabilityKind::VacuumAreas,
        name: "Clean areas".into(),
        writable: true,
        unit: None,
        value: CapabilityValue::TextList(vec!["Lounge".into()]),
        state_class: None,
        options: vec!["Lounge".into(), "Kitchen".into(), "Bedroom".into()],
        constraints: None,
    };

    assert!(capability.accepts(&CapabilityValue::TextList(vec![
        "Lounge".into(),
        "Kitchen".into(),
    ])));
    assert!(!capability.accepts(&CapabilityValue::TextList(vec![])));
    assert!(!capability.accepts(&CapabilityValue::TextList(vec!["Garage".into(),])));
    assert!(!capability.accepts(&CapabilityValue::TextList(vec![
        "Lounge".into(),
        "Lounge".into(),
    ])));
}
