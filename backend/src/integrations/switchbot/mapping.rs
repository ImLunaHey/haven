use serde_json::{Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub hub_id: Option<String>,
    pub status: Value,
    pub online: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: &'static str,
    pub parameter: Value,
}

impl DeviceSnapshot {
    pub(super) fn from_inventory(value: &Value) -> Option<Self> {
        let device_type = value.get("deviceType")?.as_str()?.to_owned();
        if !supported_device(&device_type) {
            return None;
        }
        let id = value.get("deviceId")?.as_str()?.to_owned();
        Some(Self {
            id,
            name: value
                .get("deviceName")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(&device_type)
                .to_owned(),
            device_type,
            hub_id: value
                .get("hubDeviceId")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            status: Value::Null,
            online: false,
        })
    }

    pub(super) fn with_status(mut self, status: Value, online: bool) -> Self {
        self.status = status;
        self.online = online;
        self
    }
}

pub fn supported_device(device_type: &str) -> bool {
    is_lock(device_type)
        || is_curtain(device_type)
        || matches!(
            device_type,
            "Blind Tilt" | "Roller Shade" | "Garage Door Opener"
        )
        || device_type == "Smart Radiator Thermostat"
}

pub fn device_address(id: &str) -> String {
    format!("switchbot:{id}")
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut observations = vec![observed(
        "Connected",
        CapabilityKind::Connectivity,
        CapabilityValue::Boolean(device.online),
        None,
        false,
        vec![],
    )];
    if !device.online {
        return observations;
    }
    if let Some(battery) = number(&device.status, "battery") {
        observations.push(observed(
            "Battery",
            CapabilityKind::Battery,
            CapabilityValue::Number(battery.clamp(0.0, 100.0)),
            Some("%"),
            false,
            vec![],
        ));
    }
    match device.device_type.as_str() {
        kind if is_lock(kind) => map_lock(&device.status, &mut observations),
        kind if is_curtain(kind) || kind == "Roller Shade" => {
            map_position_cover(&device.status, &mut observations)
        }
        "Blind Tilt" => map_blind(&device.status, &mut observations),
        "Garage Door Opener" => map_garage(&device.status, &mut observations),
        "Smart Radiator Thermostat" => map_radiator(&device.status, &mut observations),
        _ => {}
    }
    observations
}

pub fn command(
    device_type: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    match (kind, value) {
        (CapabilityKind::Lock, CapabilityValue::Boolean(locked)) if is_lock(device_type) => {
            Some(Command {
                name: if *locked { "lock" } else { "unlock" },
                parameter: json!("default"),
            })
        }
        (CapabilityKind::CoverPosition, CapabilityValue::Number(position))
            if is_curtain(device_type) =>
        {
            Some(Command {
                name: "setPosition",
                parameter: json!(format!("0,ff,{}", 100.0 - position.clamp(0.0, 100.0))),
            })
        }
        (CapabilityKind::CoverPosition, CapabilityValue::Number(position))
            if device_type == "Roller Shade" =>
        {
            Some(Command {
                name: "setPosition",
                parameter: json!(100.0 - position.clamp(0.0, 100.0)),
            })
        }
        (CapabilityKind::CoverTilt, CapabilityValue::Number(position))
            if device_type == "Blind Tilt" =>
        {
            Some(Command {
                name: "setPosition",
                parameter: json!(format!("up;{}", position.clamp(0.0, 100.0))),
            })
        }
        (CapabilityKind::CoverState, CapabilityValue::Text(state)) if is_cover(device_type) => {
            Some(Command {
                name: match state.as_str() {
                    "open" | "opening" => "turnOn",
                    "closed" | "closing" => "turnOff",
                    "paused" if is_curtain(device_type) => "pause",
                    _ => return None,
                },
                parameter: json!("default"),
            })
        }
        (CapabilityKind::TargetTemperature, CapabilityValue::Number(temperature))
            if device_type == "Smart Radiator Thermostat" && (4.0..=35.0).contains(temperature) =>
        {
            Some(Command {
                name: "setManualModeTemperature",
                parameter: json!(temperature.to_string()),
            })
        }
        (CapabilityKind::HvacMode, CapabilityValue::Text(mode))
            if device_type == "Smart Radiator Thermostat" =>
        {
            Some(Command {
                name: "setMode",
                parameter: json!(match mode.as_str() {
                    "off" => 2,
                    "heat" => 1,
                    _ => return None,
                }),
            })
        }
        (CapabilityKind::ClimatePreset, CapabilityValue::Text(preset))
            if device_type == "Smart Radiator Thermostat" =>
        {
            Some(Command {
                name: "setMode",
                parameter: json!(match preset.as_str() {
                    "schedule" => 0,
                    "manual" => 1,
                    "off" => 2,
                    "eco" => 3,
                    "comfort" => 4,
                    "boost" => 5,
                    _ => return None,
                }),
            })
        }
        _ => None,
    }
}

fn map_lock(status: &Value, observations: &mut Vec<ObservedCapability>) {
    let Some(state) = status.get("lockState").and_then(Value::as_str) else {
        return;
    };
    observations.push(observed(
        "Locked",
        CapabilityKind::Lock,
        CapabilityValue::Boolean(matches!(state, "locked" | "latchBoltLocked" | "halfLocked")),
        None,
        true,
        vec![],
    ));
    observations.push(observed(
        "Lock problem",
        CapabilityKind::Problem,
        CapabilityValue::Boolean(state == "jammed"),
        None,
        false,
        vec![],
    ));
}

fn map_position_cover(status: &Value, observations: &mut Vec<ObservedCapability>) {
    let Some(raw) = number(status, "slidePosition") else {
        return;
    };
    let position = 100.0 - raw.clamp(0.0, 100.0);
    observations.push(observed(
        "Position",
        CapabilityKind::CoverPosition,
        CapabilityValue::Number(position),
        Some("%"),
        true,
        vec![],
    ));
    observations.push(cover_state(position, true));
}

fn map_blind(status: &Value, observations: &mut Vec<ObservedCapability>) {
    let Some(raw) = number(status, "slidePosition") else {
        return;
    };
    let tilt = if raw > 50.0 {
        100.0 - ((raw - 50.0) * 2.0)
    } else {
        100.0 - ((50.0 - raw) * 2.0)
    };
    observations.push(observed(
        "Tilt",
        CapabilityKind::CoverTilt,
        CapabilityValue::Number(tilt.clamp(0.0, 100.0)),
        Some("%"),
        true,
        vec![],
    ));
    observations.push(cover_state(tilt, false));
}

fn map_garage(status: &Value, observations: &mut Vec<ObservedCapability>) {
    let Some(closed) = status
        .get("doorStatus")
        .and_then(Value::as_i64)
        .map(|state| state == 1)
    else {
        return;
    };
    observations.push(observed(
        "Garage door",
        CapabilityKind::GarageDoor,
        CapabilityValue::Boolean(!closed),
        None,
        false,
        vec![],
    ));
    observations.push(observed(
        "State",
        CapabilityKind::CoverState,
        CapabilityValue::Text(if closed { "closed" } else { "open" }.into()),
        None,
        true,
        vec!["open".into(), "closed".into()],
    ));
}

fn map_radiator(status: &Value, observations: &mut Vec<ObservedCapability>) {
    if let Some(temperature) = number(status, "temperature") {
        observations.push(observed(
            "Temperature",
            CapabilityKind::Temperature,
            CapabilityValue::Number(temperature),
            Some("°C"),
            false,
            vec![],
        ));
        observations.push(observed(
            "Target temperature",
            CapabilityKind::TargetTemperature,
            CapabilityValue::Number(temperature),
            Some("°C"),
            true,
            vec![],
        ));
    }
    let mode = status.get("mode").and_then(Value::as_i64).unwrap_or(2);
    let preset = match mode {
        0 => "schedule",
        1 => "manual",
        3 => "eco",
        4 => "comfort",
        5 => "boost",
        _ => "off",
    };
    observations.push(observed(
        "Mode",
        CapabilityKind::HvacMode,
        CapabilityValue::Text(if mode == 2 { "off" } else { "heat" }.into()),
        None,
        true,
        vec!["off".into(), "heat".into()],
    ));
    observations.push(observed(
        "Preset",
        CapabilityKind::ClimatePreset,
        CapabilityValue::Text(preset.into()),
        None,
        true,
        vec![
            "schedule".into(),
            "manual".into(),
            "off".into(),
            "eco".into(),
            "comfort".into(),
            "boost".into(),
        ],
    ));
}

fn cover_state(position: f64, stoppable: bool) -> ObservedCapability {
    observed(
        "State",
        CapabilityKind::CoverState,
        CapabilityValue::Text(if position <= 0.0 { "closed" } else { "open" }.into()),
        None,
        true,
        if stoppable {
            vec!["open".into(), "closed".into(), "paused".into()]
        } else {
            vec!["open".into(), "closed".into()]
        },
    )
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse::<f64>().ok())
    })
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options,
    }
}

fn is_lock(device_type: &str) -> bool {
    device_type.starts_with("Smart Lock")
        || matches!(device_type, "Lock Vision" | "Lock Vision Pro")
}

fn is_curtain(device_type: &str) -> bool {
    matches!(
        device_type,
        "Curtain" | "Curtain3" | "Curtain 3" | "Curtain 4"
    )
}

fn is_cover(device_type: &str) -> bool {
    is_curtain(device_type) || matches!(device_type, "Roller Shade" | "Garage Door Opener")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(device_type: &str, status: Value) -> DeviceSnapshot {
        DeviceSnapshot {
            id: "device-1".into(),
            name: "Device".into(),
            device_type: device_type.into(),
            hub_id: Some("hub".into()),
            status,
            online: true,
        }
    }

    #[test]
    fn maps_locks_and_does_not_hide_a_jam() {
        let values = observations(&snapshot(
            "Smart Lock Pro",
            json!({"lockState":"jammed","battery":42}),
        ));
        assert!(values.iter().any(|value| value.kind == CapabilityKind::Lock
            && value.value == CapabilityValue::Boolean(false)
            && value.writable));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Problem
                    && value.value == CapabilityValue::Boolean(true))
        );
    }

    #[test]
    fn converts_provider_closure_to_haven_open_position() {
        let values = observations(&snapshot("Curtain 3", json!({"slidePosition":25})));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::CoverPosition
                    && value.value == CapabilityValue::Number(75.0))
        );
        assert_eq!(
            command(
                "Curtain 3",
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(75.0)
            ),
            Some(Command {
                name: "setPosition",
                parameter: json!("0,ff,25")
            })
        );
    }

    #[test]
    fn maps_radiator_modes_and_bounded_commands() {
        let values = observations(&snapshot(
            "Smart Radiator Thermostat",
            json!({"temperature":"21.5","mode":3,"battery":90}),
        ));
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::ClimatePreset
                    && value.value == CapabilityValue::Text("eco".into()))
        );
        assert!(
            command(
                "Smart Radiator Thermostat",
                &CapabilityKind::TargetTemperature,
                &CapabilityValue::Number(36.0)
            )
            .is_none()
        );
        assert_eq!(
            command(
                "Smart Radiator Thermostat",
                &CapabilityKind::HvacMode,
                &CapabilityValue::Text("off".into())
            )
            .unwrap()
            .parameter,
            json!(2)
        );
    }

    #[test]
    fn ignores_inventory_outside_the_supported_slice() {
        assert!(DeviceSnapshot::from_inventory(&json!({"deviceId":"1","deviceName":"Lamp","deviceType":"Color Bulb","hubDeviceId":"hub"})).is_none());
    }
}
