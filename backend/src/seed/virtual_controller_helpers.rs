use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityConstraints, CapabilityKind, CapabilityValue, Device, DeviceMetadata,
    HelperDefinition, HelperKind, HelperOptions, VirtualDeviceTemplate,
};

use super::empty_constraints;

pub(super) fn build(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    name: &str,
    helper: HelperOptions,
) -> Option<Device> {
    match template {
        VirtualDeviceTemplate::GenericThermostat => Some(controller_helper_device(
            room_id,
            name,
            ("generic_thermostat", HelperKind::GenericThermostat),
            helper,
            (21.0, "°C", CapabilityKind::TargetTemperature),
        )),
        VirtualDeviceTemplate::GenericHygrostat => Some(controller_helper_device(
            room_id,
            name,
            ("generic_hygrostat", HelperKind::GenericHygrostat),
            helper,
            (55.0, "%", CapabilityKind::TargetHumidity),
        )),
        VirtualDeviceTemplate::Timer => Some(timer_helper_device(room_id, name, helper)),
        _ => None,
    }
}

fn controller_helper_device(
    room_id: Uuid,
    name: &str,
    identity: (&str, HelperKind),
    helper: HelperOptions,
    target: (f64, &str, CapabilityKind),
) -> Device {
    let target_id = Uuid::new_v4();
    let active_id = Uuid::new_v4();
    let measurement_id = helper
        .source_capability_ids
        .as_ref()
        .and_then(|ids| ids.first())
        .copied()
        .unwrap_or_else(Uuid::nil);
    let target_value = helper.initial_number.unwrap_or(target.0);
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: name.into(),
        available: true,
        capabilities: vec![
            Capability {
                id: target_id,
                kind: target.2,
                name: "Target".into(),
                writable: true,
                unit: Some(target.1.into()),
                value: CapabilityValue::Number(target_value),
                state_class: None,
                options: vec![],
                constraints: Some(CapabilityConstraints {
                    minimum: helper.minimum,
                    maximum: helper.maximum,
                    step: Some(helper.step.unwrap_or(0.5)),
                    ..empty_constraints()
                }),
            },
            Capability {
                id: active_id,
                kind: CapabilityKind::Running,
                name: "Calling for service".into(),
                writable: false,
                unit: None,
                value: CapabilityValue::Boolean(false),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ],
        metadata: DeviceMetadata {
            protocol: Some(identity.0.into()),
            integration: Some("helper".into()),
            control_policy: None,
            helper: Some(HelperDefinition {
                kind: identity.1,
                source_capability_ids: vec![measurement_id, target_id],
                mode: helper.mode,
                lower: helper.lower,
                upper: helper.upper,
                window: 2,
                coefficients: vec![],
                options: vec![],
                timezone: None,
                output_capability_id: Some(active_id),
                actuator_capability_id: helper.actuator_capability_id,
            }),
            ..DeviceMetadata::default()
        },
    }
}

fn timer_helper_device(room_id: Uuid, name: &str, helper: HelperOptions) -> Device {
    let duration = helper.initial_number.unwrap_or(300.0).round().max(1.0);
    let state_id = Uuid::new_v4();
    let remaining_id = Uuid::new_v4();
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: name.into(),
        available: true,
        capabilities: vec![
            Capability {
                id: state_id,
                kind: CapabilityKind::Enumeration,
                name: "State".into(),
                writable: true,
                unit: None,
                value: CapabilityValue::Text("idle".into()),
                state_class: None,
                options: vec!["idle".into(), "active".into(), "paused".into()],
                constraints: None,
            },
            Capability {
                id: remaining_id,
                kind: CapabilityKind::Duration,
                name: "Remaining".into(),
                writable: false,
                unit: Some("s".into()),
                value: CapabilityValue::Number(duration),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ],
        metadata: DeviceMetadata {
            protocol: Some("timer".into()),
            integration: Some("helper".into()),
            control_policy: None,
            helper: Some(HelperDefinition {
                kind: HelperKind::Timer,
                source_capability_ids: vec![state_id],
                mode: None,
                lower: Some(duration),
                upper: None,
                window: 2,
                coefficients: vec![],
                options: vec![],
                timezone: None,
                output_capability_id: Some(remaining_id),
                actuator_capability_id: None,
            }),
            ..DeviceMetadata::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_exposes_target_and_running_state() {
        let source = Uuid::new_v4();
        let thermostat = build(
            VirtualDeviceTemplate::GenericThermostat,
            Uuid::new_v4(),
            "Heating",
            HelperOptions {
                source_capability_ids: Some(vec![source]),
                actuator_capability_id: Some(Uuid::new_v4()),
                ..HelperOptions::default()
            },
        )
        .unwrap();

        assert_eq!(thermostat.capabilities.len(), 2);
        assert_eq!(
            thermostat.metadata.helper.as_ref().unwrap().kind,
            HelperKind::GenericThermostat
        );
    }

    #[test]
    fn timer_starts_idle_with_configured_duration() {
        let timer = build(
            VirtualDeviceTemplate::Timer,
            Uuid::new_v4(),
            "Laundry timer",
            HelperOptions {
                initial_number: Some(600.0),
                ..HelperOptions::default()
            },
        )
        .unwrap();

        assert_eq!(timer.capabilities[1].value, CapabilityValue::Number(600.0));
    }
}
