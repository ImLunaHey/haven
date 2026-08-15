use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub config_id: String,
    pub identity: String,
    pub name: String,
    pub host: String,
    pub model: String,
    pub firmware: Option<String>,
    pub relays: Vec<String>,
    pub online: bool,
}

impl DeviceSnapshot {
    pub(super) fn from_info(
        config_id: &str,
        name: &str,
        host: &str,
        value: Value,
    ) -> Result<Self, super::DoorBirdError> {
        let hardware_id = value
            .get("WIFI_MAC_ADDR")
            .and_then(Value::as_str)
            .map(|value| {
                value
                    .chars()
                    .filter(|character| character.is_ascii_hexdigit())
                    .collect::<String>()
            })
            .filter(|value| !value.is_empty());
        let identity = hardware_id
            .unwrap_or_else(|| config_id.to_owned())
            .to_ascii_lowercase();
        let model = value
            .get("DEVICE-TYPE")
            .and_then(Value::as_str)
            .unwrap_or("DoorBird IP video door station")
            .to_owned();
        let firmware = value
            .get("FIRMWARE")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let relays = value
            .get("RELAYS")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            config_id: config_id.into(),
            identity,
            name: name.into(),
            host: host.into(),
            model,
            firmware,
            relays,
            online: true,
        })
    }
}

pub fn device_address(identity: &str) -> String {
    format!("doorbird:{identity}")
}
pub fn camera_id(identity: &str) -> String {
    device_address(identity)
}

pub fn observations(
    device: &DeviceSnapshot,
    doorbell: bool,
    motion: bool,
) -> Vec<ObservedCapability> {
    let mut values = vec![
        observed(
            "Connected",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(device.online),
            false,
        ),
        observed(
            "Doorbell",
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text(if doorbell { "press" } else { "idle" }.into()),
            false,
        ),
        observed(
            "Motion",
            CapabilityKind::Motion,
            CapabilityValue::Boolean(motion),
            false,
        ),
        observed(
            "Camera",
            CapabilityKind::CameraStream,
            CapabilityValue::Text(format!(
                "/api/cameras/{}/snapshot",
                camera_id(&device.identity)
            )),
            false,
        ),
        observed(
            "Snapshot",
            CapabilityKind::Snapshot,
            CapabilityValue::Text(format!(
                "/api/cameras/{}/snapshot",
                camera_id(&device.identity)
            )),
            false,
        ),
    ];
    values.extend(device.relays.iter().map(|relay| {
        observed(
            &format!("Door relay {relay}"),
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text("press".into()),
            true,
        )
    }));
    values
}

pub fn relay_command(
    device: &DeviceSnapshot,
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<String> {
    if kind != &CapabilityKind::ButtonEvent || value != &CapabilityValue::Text("press".into()) {
        return None;
    }
    let relay = name.strip_prefix("Door relay ")?;
    device
        .relays
        .iter()
        .find(|candidate| candidate.as_str() == relay)
        .cloned()
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_stable_identity_and_only_reported_relays() {
        let device = DeviceSnapshot::from_info("front", "Front door", "http://doorbird.local", json!({"WIFI_MAC_ADDR":"1C:CA:E3:AA:BB:CC","DEVICE-TYPE":"DoorBird D2101V","FIRMWARE":"000125","RELAYS":["1","2"]})).unwrap();
        assert_eq!(device.identity, "1ccae3aabbcc");
        assert_eq!(device_address(&device.identity), "doorbird:1ccae3aabbcc");
        assert_eq!(
            relay_command(
                &device,
                "Door relay 2",
                &CapabilityKind::ButtonEvent,
                &CapabilityValue::Text("press".into())
            ),
            Some("2".into())
        );
        assert!(
            relay_command(
                &device,
                "Door relay 3",
                &CapabilityKind::ButtonEvent,
                &CapabilityValue::Text("press".into())
            )
            .is_none()
        );
    }
}
