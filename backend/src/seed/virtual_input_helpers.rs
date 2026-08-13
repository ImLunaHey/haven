use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityConstraints, CapabilityKind, CapabilityValue, Device, DeviceMetadata,
    HelperOptions, VirtualDeviceTemplate,
};

use super::empty_constraints;

pub(super) fn build(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    name: &str,
    helper: &HelperOptions,
) -> Option<Device> {
    use VirtualDeviceTemplate::*;
    Some(match template {
        InputBoolean => input_boolean(room_id, name, helper),
        InputNumber => input_number(room_id, name, helper),
        InputDatetime => input_datetime(room_id, name, helper),
        InputSelect => input_select(room_id, name, helper),
        InputText => input_text(room_id, name, helper),
        InputButton => input_button(room_id, name),
        Counter => counter(room_id, name, helper),
        _ => return None,
    })
}

fn input_boolean(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    helper_device(
        room_id,
        (name, "input_boolean"),
        CapabilityKind::GenericBoolean,
        CapabilityValue::Boolean(helper.initial_boolean.unwrap_or(false)),
        None,
        vec![],
        None,
    )
}

fn input_number(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    let minimum = helper.minimum.unwrap_or(0.0);
    let constraints = CapabilityConstraints {
        minimum: Some(minimum),
        maximum: Some(helper.maximum.unwrap_or(100.0)),
        step: Some(helper.step.unwrap_or(1.0)),
        ..empty_constraints()
    };
    helper_device(
        room_id,
        (name, "input_number"),
        CapabilityKind::Count,
        CapabilityValue::Number(helper.initial_number.unwrap_or(minimum)),
        helper.unit.clone(),
        vec![],
        Some(constraints),
    )
}

fn input_datetime(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    let has_date = helper.has_date.unwrap_or(true);
    let has_time = helper.has_time.unwrap_or(true);
    let initial = helper
        .initial_text
        .clone()
        .unwrap_or_else(|| match (has_date, has_time) {
            (true, true) => chrono::Utc::now().format("%Y-%m-%dT%H:%M").to_string(),
            (true, false) => chrono::Utc::now().format("%Y-%m-%d").to_string(),
            _ => chrono::Utc::now().format("%H:%M").to_string(),
        });
    helper_device(
        room_id,
        (name, "input_datetime"),
        CapabilityKind::Timestamp,
        CapabilityValue::Text(initial),
        None,
        vec![],
        Some(CapabilityConstraints {
            has_date,
            has_time,
            ..empty_constraints()
        }),
    )
}

fn input_select(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    let options = helper
        .options
        .clone()
        .unwrap_or_else(|| vec!["Home".into(), "Away".into()]);
    let initial = helper
        .initial_text
        .as_ref()
        .filter(|initial| options.contains(initial))
        .cloned()
        .unwrap_or_else(|| options[0].clone());
    helper_device(
        room_id,
        (name, "input_select"),
        CapabilityKind::Enumeration,
        CapabilityValue::Text(initial),
        None,
        options,
        None,
    )
}

fn input_text(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    helper_device(
        room_id,
        (name, "input_text"),
        CapabilityKind::Text,
        CapabilityValue::Text(helper.initial_text.clone().unwrap_or_default()),
        None,
        vec![],
        Some(CapabilityConstraints {
            minimum_length: Some(helper.minimum_length.unwrap_or(0)),
            maximum_length: Some(helper.maximum_length.unwrap_or(100)),
            pattern: helper.pattern.clone(),
            password: helper.password.unwrap_or(false),
            ..empty_constraints()
        }),
    )
}

fn input_button(room_id: Uuid, name: &str) -> Device {
    helper_device(
        room_id,
        (name, "input_button"),
        CapabilityKind::ButtonEvent,
        CapabilityValue::Text("press".into()),
        None,
        vec!["press".into()],
        None,
    )
}

fn counter(room_id: Uuid, name: &str, helper: &HelperOptions) -> Device {
    let minimum = helper.minimum.unwrap_or(0.0);
    helper_device(
        room_id,
        (name, "counter"),
        CapabilityKind::Count,
        CapabilityValue::Number(helper.initial_number.unwrap_or(minimum)),
        None,
        vec![],
        Some(CapabilityConstraints {
            minimum: Some(minimum),
            maximum: Some(helper.maximum.unwrap_or(f64::MAX)),
            step: Some(helper.step.unwrap_or(1.0)),
            ..empty_constraints()
        }),
    )
}

fn helper_device(
    room_id: Uuid,
    identity: (&str, &str),
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<String>,
    options: Vec<String>,
    constraints: Option<CapabilityConstraints>,
) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: identity.0.into(),
        available: true,
        capabilities: vec![Capability {
            id: Uuid::new_v4(),
            kind,
            name: "Value".into(),
            writable: true,
            unit,
            value,
            state_class: None,
            options,
            constraints,
        }],
        metadata: DeviceMetadata {
            protocol: Some(identity.1.into()),
            integration: Some("helper".into()),
            ..DeviceMetadata::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_helper_preserves_constraints_and_initial_value() {
        let device = build(
            VirtualDeviceTemplate::InputNumber,
            Uuid::new_v4(),
            "Target",
            &HelperOptions {
                minimum: Some(5.0),
                maximum: Some(30.0),
                step: Some(0.5),
                initial_number: Some(21.5),
                ..HelperOptions::default()
            },
        )
        .unwrap();

        assert_eq!(device.capabilities[0].value, CapabilityValue::Number(21.5));
        assert_eq!(
            device.capabilities[0].constraints.as_ref().unwrap().step,
            Some(0.5)
        );
        assert_eq!(device.metadata.integration.as_deref(), Some("helper"));
    }
}
