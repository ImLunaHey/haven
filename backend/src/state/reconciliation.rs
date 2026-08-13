use uuid::Uuid;

use crate::{
    domain::{
        Capability, CapabilityKind, CapabilityStateClass, CapabilityValue, Device, EnergyRole,
    },
    integrations::{self, ObservedCapability},
};

pub(crate) fn capability_display_name(kind: &crate::domain::CapabilityKind) -> String {
    let value = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "sensor".into());
    value
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn reconcile_device_observations(
    device: &mut Device,
    observations: &[ObservedCapability],
) -> (bool, Vec<(Uuid, Uuid, CapabilityValue)>) {
    let mut structure_changed = false;
    if device.metadata.energy_role.is_none()
        && let Some(role) = inferred_energy_role(observations)
    {
        device.metadata.energy_role = Some(role);
        structure_changed = true;
    }
    let targets = observations
        .iter()
        .filter_map(|observation| {
            let (position, renamed) = matching_capability(device, observation);
            structure_changed |= renamed;
            let position = position.unwrap_or_else(|| {
                structure_changed = true;
                device
                    .capabilities
                    .push(capability_from_observation(observation));
                device.capabilities.len() - 1
            });
            let capability = &mut device.capabilities[position];
            capability.writable = observation.writable;
            let state_class = state_class_for_observation(observation);
            if capability.state_class != state_class {
                capability.state_class = state_class;
                structure_changed = true;
            }
            if !observation.options.is_empty() {
                capability.options = observation.options.clone();
            }
            if is_transient_idle(observation) {
                return None;
            }
            integrations::convert_observation_unit(
                &observation.value,
                observation.unit.as_deref(),
                capability.unit.as_deref(),
            )
            .map(|value| (device.id, capability.id, value))
        })
        .collect();
    (structure_changed, targets)
}

fn is_transient_idle(observation: &ObservedCapability) -> bool {
    matches!(
        observation.kind,
        CapabilityKind::ButtonEvent | CapabilityKind::DimmerEvent
    ) && matches!(&observation.value, CapabilityValue::Text(value) if value == "idle")
}

fn matching_capability(
    device: &mut Device,
    observation: &ObservedCapability,
) -> (Option<usize>, bool) {
    let exact = device.capabilities.iter().position(|capability| {
        capability.kind == observation.kind
            && observation
                .name
                .as_ref()
                .is_none_or(|name| capability.name == *name)
    });
    if exact.is_some() || observation.name.is_none() {
        return (exact, false);
    }
    let matching = device
        .capabilities
        .iter()
        .enumerate()
        .filter(|(_, capability)| capability.kind == observation.kind)
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let Some(&position) = matching.first().filter(|_| matching.len() == 1) else {
        return (None, false);
    };
    let capability = &mut device.capabilities[position];
    if capability.name != capability_display_name(&capability.kind) {
        return (None, false);
    }
    capability.name = observation.name.clone().unwrap_or_default();
    (Some(position), true)
}

pub(crate) fn capability_from_observation(observation: &ObservedCapability) -> Capability {
    Capability {
        id: Uuid::new_v4(),
        name: observation
            .name
            .clone()
            .unwrap_or_else(|| capability_display_name(&observation.kind)),
        kind: observation.kind.clone(),
        writable: observation.writable,
        unit: observation.unit.clone(),
        value: observation.value.clone(),
        state_class: state_class_for_observation(observation),
        options: observation.options.clone(),
        constraints: None,
    }
}

fn state_class_for_observation(observation: &ObservedCapability) -> Option<CapabilityStateClass> {
    observation.value.number().map(|_| {
        if observation.kind == CapabilityKind::Energy {
            CapabilityStateClass::TotalIncreasing
        } else {
            CapabilityStateClass::Measurement
        }
    })
}

pub(crate) fn inferred_energy_role(observations: &[ObservedCapability]) -> Option<EnergyRole> {
    observations
        .iter()
        .any(|observation| {
            matches!(
                observation.kind,
                CapabilityKind::Power | CapabilityKind::Energy
            )
        })
        .then_some(EnergyRole::Load)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CapabilityKind, DeviceMetadata};

    #[test]
    fn preserves_multiple_named_capabilities_of_the_same_kind() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: "Transmission".into(),
            available: true,
            capabilities: Vec::new(),
            metadata: DeviceMetadata::default(),
        };
        let observations = [
            ObservedCapability {
                name: Some("Download rate".into()),
                kind: CapabilityKind::DataRate,
                value: CapabilityValue::Number(12_000.0),
                unit: Some("B/s".into()),
                writable: false,
                options: Vec::new(),
            },
            ObservedCapability {
                name: Some("Upload rate".into()),
                kind: CapabilityKind::DataRate,
                value: CapabilityValue::Number(800.0),
                unit: Some("B/s".into()),
                writable: false,
                options: Vec::new(),
            },
        ];

        let (added, targets) = reconcile_device_observations(&mut device, &observations);
        assert!(added);
        assert_eq!(targets.len(), 2);
        assert_eq!(device.capabilities.len(), 2);
        assert_eq!(device.capabilities[0].name, "Download rate");
        assert_eq!(device.capabilities[1].name, "Upload rate");

        let (added_again, targets_again) =
            reconcile_device_observations(&mut device, &observations);
        assert!(!added_again);
        assert_eq!(targets_again.len(), 2);
        assert_eq!(device.capabilities.len(), 2);
    }

    #[test]
    fn upgrades_a_single_default_capability_to_its_discovered_name() {
        let mut device = crate::seed::seed().0.rooms.remove(0).devices.remove(0);
        device.capabilities.clear();
        device.capabilities.push(Capability {
            id: Uuid::new_v4(),
            name: "Switch".into(),
            kind: CapabilityKind::Switch,
            writable: true,
            unit: None,
            value: CapabilityValue::Boolean(true),
            state_class: None,
            options: vec![],
            constraints: None,
        });
        let observations = [ObservedCapability {
            name: Some("Display".into()),
            kind: CapabilityKind::Switch,
            value: CapabilityValue::Boolean(true),
            unit: None,
            writable: true,
            options: vec![],
        }];

        let (changed, targets) = reconcile_device_observations(&mut device, &observations);

        assert!(changed);
        assert_eq!(targets.len(), 1);
        assert_eq!(device.capabilities.len(), 1);
        assert_eq!(device.capabilities[0].name, "Display");
    }

    #[test]
    fn cumulative_energy_is_created_as_a_total_increasing_measurement() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: "Smart plug".into(),
            available: true,
            capabilities: Vec::new(),
            metadata: DeviceMetadata::default(),
        };
        let observations = [ObservedCapability {
            name: None,
            kind: CapabilityKind::Energy,
            value: CapabilityValue::Number(4.2),
            unit: Some("kWh".into()),
            writable: false,
            options: Vec::new(),
        }];
        reconcile_device_observations(&mut device, &observations);
        assert!(matches!(
            device.capabilities[0].state_class,
            Some(CapabilityStateClass::TotalIncreasing)
        ));
        assert_eq!(device.metadata.energy_role, Some(EnergyRole::Load));

        device.capabilities[0].state_class = Some(CapabilityStateClass::Measurement);
        let (changed, _) = reconcile_device_observations(&mut device, &observations);
        assert!(changed);
        assert_eq!(
            device.capabilities[0].state_class,
            Some(CapabilityStateClass::TotalIncreasing)
        );
    }

    #[test]
    fn power_telemetry_promotes_an_unclassified_device_to_an_energy_load() {
        let observations = [ObservedCapability {
            name: None,
            kind: CapabilityKind::Power,
            value: CapabilityValue::Number(12.5),
            unit: Some("W".into()),
            writable: false,
            options: Vec::new(),
        }];
        assert_eq!(inferred_energy_role(&observations), Some(EnergyRole::Load));

        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: "Socket".into(),
            available: true,
            capabilities: Vec::new(),
            metadata: DeviceMetadata::default(),
        };
        let (changed, _) = reconcile_device_observations(&mut device, &observations);
        assert!(changed);
        assert_eq!(device.metadata.energy_role, Some(EnergyRole::Load));
    }

    #[test]
    fn transient_idle_discovery_cannot_erase_the_last_controller_action() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: "Rotary controller".into(),
            available: true,
            capabilities: Vec::new(),
            metadata: DeviceMetadata::default(),
        };
        let observation = |value: &str| ObservedCapability {
            name: Some("Channel 1 dial".into()),
            kind: CapabilityKind::DimmerEvent,
            value: CapabilityValue::Text(value.into()),
            unit: None,
            writable: false,
            options: Vec::new(),
        };

        let (_, initial_targets) =
            reconcile_device_observations(&mut device, &[observation("idle")]);
        assert!(initial_targets.is_empty());
        assert_eq!(
            device.capabilities[0].value,
            CapabilityValue::Text("idle".into())
        );

        let (_, action_targets) =
            reconcile_device_observations(&mut device, &[observation("clockwise_18")]);
        assert_eq!(action_targets.len(), 1);
        device.capabilities[0].value = action_targets[0].2.clone();

        let (_, trailing_idle_targets) =
            reconcile_device_observations(&mut device, &[observation("idle")]);
        assert!(trailing_idle_targets.is_empty());
        assert_eq!(
            device.capabilities[0].value,
            CapabilityValue::Text("clockwise_18".into())
        );
    }
}
