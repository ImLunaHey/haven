use uuid::Uuid;

use crate::{
    domain::{Capability, CapabilityStateClass, CapabilityValue, Device},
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
    let mut added_capabilities = false;
    let targets = observations
        .iter()
        .filter_map(|observation| {
            let position = device.capabilities.iter().position(|capability| {
                capability.kind == observation.kind
                    && observation
                        .name
                        .as_ref()
                        .is_none_or(|name| capability.name == *name)
            });
            let position = position.unwrap_or_else(|| {
                added_capabilities = true;
                device.capabilities.push(Capability {
                    id: Uuid::new_v4(),
                    name: observation
                        .name
                        .clone()
                        .unwrap_or_else(|| capability_display_name(&observation.kind)),
                    kind: observation.kind.clone(),
                    writable: observation.writable,
                    unit: observation.unit.clone(),
                    value: observation.value.clone(),
                    state_class: observation.value.number().map(|_| {
                        if observation.kind == crate::domain::CapabilityKind::Energy {
                            CapabilityStateClass::TotalIncreasing
                        } else {
                            CapabilityStateClass::Measurement
                        }
                    }),
                    options: observation.options.clone(),
                    constraints: None,
                });
                device.capabilities.len() - 1
            });
            let capability = &mut device.capabilities[position];
            capability.writable = observation.writable;
            if !observation.options.is_empty() {
                capability.options = observation.options.clone();
            }
            integrations::convert_observation_unit(
                &observation.value,
                observation.unit.as_deref(),
                capability.unit.as_deref(),
            )
            .map(|value| (device.id, capability.id, value))
        })
        .collect();
    (added_capabilities, targets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CapabilityKind, DeviceMetadata};

    #[test]
    fn preserves_multiple_named_capabilities_of_the_same_kind() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Uuid::new_v4(),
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
    fn cumulative_energy_is_created_as_a_total_increasing_measurement() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Uuid::new_v4(),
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
    }
}
