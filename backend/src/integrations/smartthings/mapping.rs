mod commands;
mod observations;

use crate::{domain::ProviderDeviceMetadata, integrations::ObservedCapability};

use super::client::DeviceSnapshot;

pub use commands::{Command, command};

pub fn device_address(device_id: &str) -> String {
    format!("smartthings:{device_id}")
}

pub fn observations(snapshot: &DeviceSnapshot) -> Vec<ObservedCapability> {
    observations::from_status(&snapshot.status, snapshot.online)
}

pub fn provider_metadata(
    snapshot: &DeviceSnapshot,
    previous: Option<&ProviderDeviceMetadata>,
) -> ProviderDeviceMetadata {
    let location_id = snapshot.device.location_id.clone();
    let room_id = snapshot.device.room_id.clone();
    ProviderDeviceMetadata {
        device_id: snapshot.device.device_id.clone(),
        location_name: current_or_previous_name(
            snapshot.placement.location_name_current,
            snapshot.placement.location_name.clone(),
            previous.filter(|value| value.location_id == location_id),
            |value| value.location_name.clone(),
        ),
        room_name: current_or_previous_name(
            snapshot.placement.room_name_current,
            snapshot.placement.room_name.clone(),
            previous.filter(|value| value.location_id == location_id && value.room_id == room_id),
            |value| value.room_name.clone(),
        ),
        location_id,
        room_id,
    }
}

fn current_or_previous_name(
    current: bool,
    resolved: Option<String>,
    previous: Option<&ProviderDeviceMetadata>,
    select: impl FnOnce(&ProviderDeviceMetadata) -> Option<String>,
) -> Option<String> {
    if current {
        resolved
    } else {
        previous.and_then(select)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::{CapabilityKind, CapabilityValue},
        integrations::smartthings::client::{Device, DevicePlacement, DeviceSnapshot},
    };
    use serde_json::json;

    fn snapshot() -> DeviceSnapshot {
        DeviceSnapshot {
            device: Device {
                device_id: "device-id".into(),
                name: "outlet".into(),
                label: Some("Desk outlet".into()),
                manufacturer_name: Some("Example".into()),
                presentation_id: Some("plug".into()),
                location_id: Some("location".into()),
                room_id: Some("room".into()),
                components: vec![],
            },
            online: true,
            placement: DevicePlacement::default(),
            status: json!({"components":{"main":{
                "switch":{"switch":{"value":"on"}},
                "powerMeter":{"power":{"value":42.5,"unit":"W"}},
                "battery":{"battery":{"value":91,"unit":"%"}}
            }}}),
        }
    }

    #[test]
    fn maps_only_observed_provider_attributes() {
        let observations = observations(&snapshot());
        assert!(observations.iter().any(|item| {
            item.kind == CapabilityKind::Switch
                && item.value == CapabilityValue::Boolean(true)
                && item.writable
        }));
        assert!(observations.iter().any(|item| {
            item.kind == CapabilityKind::Power && item.value == CapabilityValue::Number(42.5)
        }));
        assert!(
            !observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Lock)
        );
    }

    #[test]
    fn maps_writable_values_to_native_commands() {
        let switch = command(
            &CapabilityKind::Switch,
            "switch",
            &CapabilityValue::Boolean(true),
        )
        .unwrap();
        assert_eq!(switch.capability, "switch");
        assert_eq!(switch.command, "on");
        let brightness = command(
            &CapabilityKind::Brightness,
            "level",
            &CapabilityValue::Number(75.0),
        )
        .unwrap();
        assert_eq!(brightness.arguments, vec![json!(75.0)]);
        assert!(
            command(
                &CapabilityKind::Temperature,
                "temperature",
                &CapabilityValue::Number(20.0)
            )
            .is_none()
        );
        let outlet = command(
            &CapabilityKind::Switch,
            "outlet 2 switch",
            &CapabilityValue::Boolean(false),
        )
        .unwrap();
        assert_eq!(outlet.component, "outlet 2");
    }

    #[test]
    fn preserves_provider_names_only_during_matching_partial_refreshes() {
        let mut snapshot = snapshot();
        snapshot.placement = DevicePlacement {
            location_name_current: false,
            room_name_current: false,
            ..DevicePlacement::default()
        };
        let previous = ProviderDeviceMetadata {
            device_id: "device-id".into(),
            location_id: Some("location".into()),
            location_name: Some("Home".into()),
            room_id: Some("room".into()),
            room_name: Some("Kitchen".into()),
        };

        let metadata = provider_metadata(&snapshot, Some(&previous));

        assert_eq!(metadata.location_name.as_deref(), Some("Home"));
        assert_eq!(metadata.room_name.as_deref(), Some("Kitchen"));
    }

    #[test]
    fn clears_deleted_rooms_and_applies_renames_from_complete_refreshes() {
        let mut snapshot = snapshot();
        snapshot.placement = DevicePlacement {
            location_name: Some("Our home".into()),
            room_name: None,
            location_name_current: true,
            room_name_current: true,
        };
        let previous = ProviderDeviceMetadata {
            room_name: Some("Old room".into()),
            ..ProviderDeviceMetadata::default()
        };

        let metadata = provider_metadata(&snapshot, Some(&previous));

        assert_eq!(metadata.location_name.as_deref(), Some("Our home"));
        assert_eq!(metadata.room_name, None);
    }
}
