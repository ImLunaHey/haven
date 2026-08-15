mod commands;
mod observations;

use crate::integrations::ObservedCapability;

use super::client::DeviceSnapshot;

pub use commands::{Command, command};

pub fn device_address(device_id: &str) -> String {
    format!("smartthings:{device_id}")
}

pub fn observations(snapshot: &DeviceSnapshot) -> Vec<ObservedCapability> {
    observations::from_status(&snapshot.status, snapshot.online)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::{CapabilityKind, CapabilityValue},
        integrations::smartthings::client::{Device, DeviceSnapshot},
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
}
