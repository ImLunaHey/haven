use serde::Deserialize;
use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::NukiError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceSnapshot {
    pub bridge_config_id: String,
    pub bridge_identity: String,
    pub nuki_id: u64,
    pub device_type: u8,
    pub name: String,
    pub firmware: Option<String>,
    pub state: Option<StateSnapshot>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StateSnapshot {
    pub mode: Option<u8>,
    pub state: Option<u8>,
    pub state_name: Option<String>,
    pub battery_critical: Option<bool>,
    pub battery_charging: Option<bool>,
    pub battery_charge_state: Option<u8>,
    pub keypad_battery_critical: Option<bool>,
    pub doorsensor_state: Option<u8>,
    pub doorsensor_state_name: Option<String>,
    pub ringaction_state: Option<bool>,
    pub ringaction_timestamp: Option<String>,
    pub timestamp: Option<String>,
    pub success: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Lock(bool),
    Unlatch,
    OpenDoor,
    RingToOpen(bool),
}

impl Command {
    pub(crate) const fn action(self) -> u8 {
        match self {
            Self::Lock(false) => 1,
            Self::Lock(true) => 2,
            Self::Unlatch | Self::OpenDoor => 3,
            Self::RingToOpen(true) => 1,
            Self::RingToOpen(false) => 2,
        }
    }
}

impl DeviceSnapshot {
    pub(crate) fn from_value(
        bridge_config_id: &str,
        bridge_identity: &str,
        value: Value,
    ) -> Result<Self, NukiError> {
        let nuki_id = value
            .get("nukiId")
            .and_then(Value::as_u64)
            .ok_or_else(|| NukiError::InvalidResponse("device is missing nukiId".into()))?;
        let device_type = value
            .get("deviceType")
            .or_else(|| value.get("type"))
            .and_then(Value::as_u64)
            .and_then(|value| u8::try_from(value).ok())
            .unwrap_or(0);
        let name = value
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Nuki {nuki_id}"));
        let state = value
            .get("lastKnownState")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|_| NukiError::InvalidResponse("device state is malformed".into()))?;
        Ok(Self {
            bridge_config_id: bridge_config_id.into(),
            bridge_identity: bridge_identity.into(),
            nuki_id,
            device_type,
            name,
            firmware: value
                .get("firmwareVersion")
                .and_then(Value::as_str)
                .map(str::to_owned),
            state,
        })
    }

    pub fn identity(&self) -> String {
        format!("{}:{}", self.device_type, self.nuki_id)
    }

    pub fn model(&self) -> &'static str {
        match self.device_type {
            0 | 4 => "Nuki Smart Lock",
            2 => "Nuki Opener",
            3 => "Nuki Smart Door",
            _ => "Nuki access device",
        }
    }

    pub fn is_lock(&self) -> bool {
        matches!(self.device_type, 0 | 3 | 4)
    }

    pub fn is_opener(&self) -> bool {
        self.device_type == 2
    }

    pub fn merge_state(&mut self, state: StateSnapshot) {
        self.state = Some(state);
    }
}

pub fn device_address(device: &DeviceSnapshot) -> String {
    format!("nuki:{}", device.identity())
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut output = vec![observed(
        "Connected",
        CapabilityKind::Connectivity,
        CapabilityValue::Boolean(device.state.is_some()),
        false,
        vec![],
    )];
    let Some(state) = &device.state else {
        return output;
    };
    if let Some(name) = state.state_name.as_deref() {
        output.push(observed(
            if device.is_opener() {
                "Opener state"
            } else {
                "Lock state"
            },
            CapabilityKind::Enumeration,
            CapabilityValue::Text(name.into()),
            false,
            vec![],
        ));
    }
    access_observations(device, state, &mut output);
    if let Some(open) = state.doorsensor_state.and_then(door_open) {
        output.push(observed(
            "Door",
            CapabilityKind::Contact,
            CapabilityValue::Boolean(open),
            false,
            vec![],
        ));
    }
    if device.is_opener()
        && let Some(ringing) = state.ringaction_state
    {
        output.push(observed(
            "Doorbell",
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text(if ringing { "press" } else { "idle" }.into()),
            false,
            vec![],
        ));
    }
    battery_observations(state, &mut output);
    output
}

fn access_observations(
    device: &DeviceSnapshot,
    state: &StateSnapshot,
    output: &mut Vec<ObservedCapability>,
) {
    if device.is_lock() {
        if let Some(locked) = state.state.and_then(locked_state) {
            output.push(observed(
                "Lock",
                CapabilityKind::Lock,
                CapabilityValue::Boolean(locked),
                true,
                vec![],
            ));
        }
        output.push(observed(
            "Unlatch",
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text("idle".into()),
            true,
            vec!["press".into()],
        ));
    } else if device.is_opener() {
        output.push(observed(
            "Open door",
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text("idle".into()),
            true,
            vec!["press".into()],
        ));
        output.push(observed(
            "Ring to open",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(state.state == Some(3)),
            true,
            vec![],
        ));
    }
}

fn battery_observations(state: &StateSnapshot, output: &mut Vec<ObservedCapability>) {
    if let Some(level) = state.battery_charge_state {
        output.push(number(
            "Battery",
            CapabilityKind::Battery,
            level as f64,
            "%",
        ));
    }
    if let Some(low) = state.battery_critical {
        output.push(observed(
            "Battery low",
            CapabilityKind::BatteryLow,
            CapabilityValue::Boolean(low),
            false,
            vec![],
        ));
    }
    if let Some(charging) = state.battery_charging {
        output.push(observed(
            "Battery charging",
            CapabilityKind::BatteryCharging,
            CapabilityValue::Boolean(charging),
            false,
            vec![],
        ));
    }
    if let Some(low) = state.keypad_battery_critical {
        output.push(observed(
            "Keypad battery low",
            CapabilityKind::BatteryLow,
            CapabilityValue::Boolean(low),
            false,
            vec![],
        ));
    }
}

pub fn command(
    device: &DeviceSnapshot,
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    match (kind, value) {
        (CapabilityKind::Lock, CapabilityValue::Boolean(locked)) if device.is_lock() => {
            Some(Command::Lock(*locked))
        }
        (CapabilityKind::ButtonEvent, CapabilityValue::Text(action))
            if device.is_lock() && name == "Unlatch" && action == "press" =>
        {
            Some(Command::Unlatch)
        }
        (CapabilityKind::ButtonEvent, CapabilityValue::Text(action))
            if device.is_opener() && name == "Open door" && action == "press" =>
        {
            Some(Command::OpenDoor)
        }
        (CapabilityKind::Switch, CapabilityValue::Boolean(enabled))
            if device.is_opener() && name == "Ring to open" =>
        {
            Some(Command::RingToOpen(*enabled))
        }
        _ => None,
    }
}

fn locked_state(state: u8) -> Option<bool> {
    match state {
        1 | 4 => Some(true),
        2 | 3 | 5 | 6 | 7 => Some(false),
        _ => None,
    }
}

fn door_open(state: u8) -> Option<bool> {
    match state {
        2 => Some(false),
        3 => Some(true),
        _ => None,
    }
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable,
        options,
    }
}

fn number(name: &str, kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    let mut observation = observed(name, kind, CapabilityValue::Number(value), false, vec![]);
    observation.unit = Some(unit.into());
    observation
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_lock_state_door_sensor_battery_and_commands() {
        let device = DeviceSnapshot::from_value(
            "hall",
            "bridge-1",
            json!({
                "deviceType": 4,
                "nukiId": 824166781,
                "name": "Front door",
                "firmwareVersion": "4.1.0",
                "lastKnownState": {
                    "state": 1,
                    "stateName": "locked",
                    "batteryCritical": false,
                    "batteryCharging": true,
                    "batteryChargeState": 78,
                    "doorsensorState": 2
                }
            }),
        )
        .unwrap();
        assert_eq!(device_address(&device), "nuki:4:824166781");
        let values = observations(&device);
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::Lock
                && value.value == CapabilityValue::Boolean(true)
                && value.writable
        }));
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::Contact && value.value == CapabilityValue::Boolean(false)
        }));
        assert_eq!(
            command(
                &device,
                "Lock",
                &CapabilityKind::Lock,
                &CapabilityValue::Boolean(false)
            ),
            Some(Command::Lock(false))
        );
    }

    #[test]
    fn offline_devices_are_retained_without_invented_controls() {
        let device = DeviceSnapshot::from_value(
            "hall",
            "bridge-1",
            json!({"deviceType": 2, "nukiId": 12, "name": "Opener"}),
        )
        .unwrap();
        assert_eq!(observations(&device).len(), 1);
        assert_eq!(
            observations(&device)[0].value,
            CapabilityValue::Boolean(false)
        );
    }

    #[test]
    fn opener_exposes_only_documented_actions() {
        let device = DeviceSnapshot::from_value(
            "hall",
            "bridge-1",
            json!({"deviceType": 2, "nukiId": 12, "name": "Opener", "lastKnownState": {"state": 3, "stateName": "rto active", "ringactionState": true, "keypadBatteryCritical": true}}),
        )
        .unwrap();
        let values = observations(&device);
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::Switch && value.value == CapabilityValue::Boolean(true)
        }));
        assert!(values.iter().any(|value| {
            value.name.as_deref() == Some("Doorbell")
                && value.value == CapabilityValue::Text("press".into())
        }));
        assert!(values.iter().any(|value| {
            value.name.as_deref() == Some("Keypad battery low")
                && value.value == CapabilityValue::Boolean(true)
        }));
        assert_eq!(
            command(
                &device,
                "Open door",
                &CapabilityKind::ButtonEvent,
                &CapabilityValue::Text("press".into())
            ),
            Some(Command::OpenDoor)
        );
    }
}
