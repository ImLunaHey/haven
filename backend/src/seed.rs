use crate::domain::*;
use uuid::Uuid;

mod demo_automations;
mod demo_home;
mod demo_scenes;
#[cfg(test)]
mod energy_devices;
mod helper_validation;
mod virtual_controller_helpers;
mod virtual_derived_helpers;
mod virtual_input_helpers;
mod virtual_physical_devices;
mod virtual_templates;
mod virtual_wall_switch;

#[cfg(test)]
pub use energy_devices::ensure_energy_devices;
pub use helper_validation::valid_helper_options;
pub use virtual_templates::virtual_device_templates;

fn cap(
    kind: CapabilityKind,
    name: &str,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> Capability {
    Capability {
        id: Uuid::new_v4(),
        kind,
        name: name.into(),
        writable,
        unit: unit.map(str::to_string),
        value,
        state_class: None,
        options: vec![],
        constraints: None,
    }
}

fn selectable_cap(
    kind: CapabilityKind,
    name: &str,
    value: CapabilityValue,
    options: &[&str],
) -> Capability {
    Capability {
        options: options.iter().map(|option| (*option).to_string()).collect(),
        ..cap(kind, name, value, None, true)
    }
}
fn sensor(room: Uuid, name: &str, kind: CapabilityKind, value: f64, unit: &str) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room),
        name: name.into(),
        available: true,
        capabilities: vec![cap(
            kind,
            name,
            CapabilityValue::Number(value),
            Some(unit),
            false,
        )],
        metadata: DeviceMetadata::default(),
    }
}
fn light(room: Uuid, name: &str) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room),
        name: name.into(),
        available: true,
        capabilities: vec![
            cap(
                CapabilityKind::Switch,
                "Power",
                CapabilityValue::Boolean(false),
                None,
                true,
            ),
            cap(
                CapabilityKind::Brightness,
                "Brightness",
                CapabilityValue::Number(0.0),
                Some("%"),
                true,
            ),
            cap(
                CapabilityKind::Power,
                "Power draw",
                CapabilityValue::Number(0.3),
                Some("W"),
                false,
            ),
        ],
        metadata: DeviceMetadata {
            energy_role: Some(EnergyRole::Load),
            ..DeviceMetadata::default()
        },
    }
}
fn presence(room: Uuid) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room),
        name: "Presence".into(),
        available: true,
        capabilities: vec![cap(
            CapabilityKind::Occupancy,
            "Occupancy",
            CapabilityValue::Boolean(false),
            None,
            false,
        )],
        metadata: DeviceMetadata::default(),
    }
}
fn position_device(room: Uuid, name: &str, kind: CapabilityKind, value: f64) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room),
        name: name.into(),
        available: true,
        capabilities: vec![cap(
            kind,
            "Position",
            CapabilityValue::Number(value),
            Some("%"),
            true,
        )],
        metadata: DeviceMetadata::default(),
    }
}

pub fn virtual_device(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    room_names: Vec<String>,
    custom_name: Option<String>,
    helper: HelperOptions,
) -> Device {
    let default_name = virtual_device_templates()
        .into_iter()
        .find(|item| item.id == template)
        .map(|item| item.name)
        .unwrap_or_else(|| "Virtual device".into());
    let mut device = if let Some(device) =
        virtual_physical_devices::build(template, room_id, &room_names, &default_name)
    {
        device
    } else if let Some(device) =
        virtual_input_helpers::build(template, room_id, &default_name, &helper)
    {
        device
    } else if let Some(device) =
        virtual_controller_helpers::build(template, room_id, &default_name, helper.clone())
    {
        device
    } else {
        virtual_derived_helpers::build(template, room_id, &default_name, helper).unwrap_or_else(
            || Device {
                id: Uuid::new_v4(),
                room_id: Some(room_id),
                name: default_name.clone(),
                available: false,
                capabilities: vec![],
                metadata: DeviceMetadata::default(),
            },
        )
    };
    if let Some(name) = custom_name.filter(|name| !name.trim().is_empty()) {
        device.name = name.trim().chars().take(80).collect();
    }
    if device.metadata.protocol.is_none() {
        device.metadata.protocol = Some("virtual".into());
    }
    if device.metadata.integration.is_none() {
        device.metadata.integration = Some("virtual".into());
    }
    device.metadata.manufacturer = Some("Haven".into());
    device.metadata.model = Some(format!("Virtual {:?}", template));
    device.metadata.last_seen = Some(chrono::Utc::now());
    device
}

fn empty_constraints() -> CapabilityConstraints {
    CapabilityConstraints {
        minimum: None,
        maximum: None,
        step: None,
        minimum_length: None,
        maximum_length: None,
        pattern: None,
        password: false,
        has_date: false,
        has_time: false,
    }
}

pub fn seed() -> (Home, Vec<Scene>, Vec<Automation>) {
    let home = demo_home::build();
    let scenes = demo_scenes::build(&home);
    let automations = demo_automations::build(&home);
    (home, scenes, automations)
}

/// First-run structure contains rooms but never silently installs test hardware.
pub fn initial() -> (Home, Vec<Scene>, Vec<Automation>) {
    let (mut home, _, _) = seed();
    for room in &mut home.rooms {
        room.devices.clear();
    }
    (home, Vec::new(), Vec::new())
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn every_input_helper_is_persistable_and_automation_ready() {
        let room = Uuid::new_v4();
        for template in [
            VirtualDeviceTemplate::InputBoolean,
            VirtualDeviceTemplate::InputNumber,
            VirtualDeviceTemplate::InputDatetime,
            VirtualDeviceTemplate::InputSelect,
            VirtualDeviceTemplate::InputText,
            VirtualDeviceTemplate::InputButton,
            VirtualDeviceTemplate::Counter,
        ] {
            let device = virtual_device(
                template,
                room,
                vec!["Lounge".into()],
                None,
                HelperOptions::default(),
            );
            assert_eq!(device.metadata.integration.as_deref(), Some("helper"));
            assert_eq!(device.capabilities.len(), 1);
            assert!(device.capabilities[0].writable);
            serde_json::to_value(device).expect("helper serializes for persistence");
        }
    }

    #[test]
    fn every_calculated_helper_has_a_persisted_typed_definition() {
        let room = Uuid::new_v4();
        let source = Uuid::new_v4();
        for template in [
            VirtualDeviceTemplate::Threshold,
            VirtualDeviceTemplate::MinMax,
            VirtualDeviceTemplate::Derivative,
            VirtualDeviceTemplate::Integral,
            VirtualDeviceTemplate::Statistics,
            VirtualDeviceTemplate::Filter,
            VirtualDeviceTemplate::Trend,
            VirtualDeviceTemplate::Group,
            VirtualDeviceTemplate::MoldIndicator,
            VirtualDeviceTemplate::Compensation,
            VirtualDeviceTemplate::Bayesian,
            VirtualDeviceTemplate::Proximity,
            VirtualDeviceTemplate::UtilityMeter,
            VirtualDeviceTemplate::HistoryStats,
            VirtualDeviceTemplate::Template,
        ] {
            let options = HelperOptions {
                source_capability_ids: Some(if template == VirtualDeviceTemplate::MoldIndicator {
                    vec![source, Uuid::new_v4(), Uuid::new_v4()]
                } else {
                    vec![source]
                }),
                mode: match template {
                    VirtualDeviceTemplate::MinMax | VirtualDeviceTemplate::Statistics => {
                        Some("mean".into())
                    }
                    VirtualDeviceTemplate::Integral => Some("hours".into()),
                    VirtualDeviceTemplate::Group => Some("any".into()),
                    VirtualDeviceTemplate::HistoryStats => Some("ratio".into()),
                    VirtualDeviceTemplate::Template => Some("mean".into()),
                    _ => None,
                },
                ..HelperOptions::default()
            };
            assert!(valid_helper_options(template, &options));
            let device = virtual_device(template, room, vec!["Lounge".into()], None, options);
            assert!(!device.capabilities[0].writable);
            assert!(
                device.metadata.helper.as_ref().is_some_and(|helper| {
                    helper.source_capability_ids.first() == Some(&source)
                })
            );
            serde_json::to_value(device).expect("calculated helper serializes for persistence");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_away_routine_is_not_suppressed_by_a_cooldown() {
        let automation = super::seed()
            .2
            .into_iter()
            .find(|automation| automation.name == "No one home")
            .expect("seeded away automation");
        assert_eq!(automation.cooldown_seconds, 0);
        assert!(!automation.actions.is_empty());
    }

    #[test]
    fn away_routine_starts_the_robot_cleaner() {
        let (home, _, automations) = super::seed();
        let cleaner = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.name == "Robot Cleaner")
            .expect("seeded robot cleaner");
        let command = cleaner
            .capabilities
            .iter()
            .find(|capability| capability.kind == CapabilityKind::VacuumCommand)
            .expect("vacuum command capability");
        let away = automations
            .iter()
            .find(|automation| automation.name == "No one home")
            .expect("away automation");

        assert!(away.actions.iter().any(|action| matches!(
            action,
            AutomationAction::SetCapability { device_id, capability_id, value }
                if *device_id == cleaner.id
                    && *capability_id == command.id
                    && value == &CapabilityValue::Text("start".into())
        )));
    }
}
