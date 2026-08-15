use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    #[serde(rename = "deviceURL")]
    pub device_url: String,
    #[serde(default)]
    pub available: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub controllable_name: String,
    #[serde(default)]
    pub states: Vec<DeviceState>,
    #[serde(default)]
    pub definition: Definition,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Definition {
    #[serde(default)]
    pub widget_name: String,
    #[serde(default)]
    pub ui_class: String,
    #[serde(default)]
    pub commands: Vec<CommandDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceState {
    pub name: String,
    #[serde(default)]
    pub value: Value,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandDefinition {
    pub command_name: String,
    #[serde(default)]
    pub nparams: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: String,
    pub parameters: Vec<Value>,
}

pub fn device_address(device_url: &str) -> String {
    format!("tahoma:{device_url}")
}

pub fn supported(device: &DeviceSnapshot) -> bool {
    is_lock(device)
        || is_cover(device)
        || is_climate(device)
        || is_alarm(device)
        || is_siren(device)
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let online = device.available && device.enabled;
    let mut values = vec![observed(
        "Connected",
        CapabilityKind::Connectivity,
        CapabilityValue::Boolean(online),
        None,
        false,
        vec![],
    )];
    if !online {
        return values;
    }
    if is_lock(device) {
        map_lock(device, &mut values);
    }
    if is_cover(device) {
        map_cover(device, &mut values);
    }
    if is_climate(device) {
        map_climate(device, &mut values);
    }
    if is_alarm(device) {
        map_alarm(device, &mut values);
    }
    if is_siren(device) {
        map_siren(device, &mut values);
    }
    values
}

pub fn command(
    device: &DeviceSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    match (kind, value) {
        (CapabilityKind::Lock, CapabilityValue::Boolean(locked)) if is_lock(device) => advertised(
            device,
            if *locked { &["lock"] } else { &["unlock"] },
            vec![],
        ),
        (CapabilityKind::CoverPosition, CapabilityValue::Number(position)) if is_cover(device) => {
            let position = 100.0 - position.clamp(0.0, 100.0);
            advertised(device, &["setClosure"], vec![number_json(position)])
        }
        (CapabilityKind::CoverTilt, CapabilityValue::Number(position)) if is_cover(device) => {
            advertised(
                device,
                &["setOrientation"],
                vec![number_json(100.0 - position.clamp(0.0, 100.0))],
            )
        }
        (CapabilityKind::CoverState, CapabilityValue::Text(state)) if is_cover(device) => {
            let candidates: &[&str] = match state.as_str() {
                "open" | "opening" => &["open", "up", "deploy", "cycle"],
                "closed" | "closing" => &["close", "down", "undeploy", "cycle"],
                "paused" => &["stop"],
                _ => return None,
            };
            advertised(device, candidates, vec![])
        }
        (CapabilityKind::TargetTemperature, CapabilityValue::Number(target))
            if is_climate(device) && (-20.0..=50.0).contains(target) =>
        {
            advertised(
                device,
                &["setTargetTemperature", "setTemperature"],
                vec![number_json(*target)],
            )
        }
        (CapabilityKind::HvacMode, CapabilityValue::Text(mode)) if is_climate(device) => {
            let (commands, parameter): (&[&str], Value) = match mode.as_str() {
                "off" => (&["setOperatingMode", "setHeatingMode", "off"], json!("off")),
                "heat" => (
                    &["setOperatingMode", "setHeatingMode", "on"],
                    json!("heating"),
                ),
                "auto" => (&["setOperatingMode", "setHeatingMode"], json!("auto")),
                _ => return None,
            };
            advertised_flexible(device, commands, parameter)
        }
        (CapabilityKind::AlarmState, CapabilityValue::Text(state)) if is_alarm(device) => {
            alarm_command(device, state)
        }
        (CapabilityKind::Siren, CapabilityValue::Boolean(on)) if is_siren(device) => advertised(
            device,
            if *on {
                &["on", "start"]
            } else {
                &["off", "stop"]
            },
            vec![],
        ),
        _ => None,
    }
}

fn map_lock(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    let Some(state) = text_state(device, &["core:LockState", "core:LockedUnlockedState"]) else {
        return;
    };
    let writable = has_command(device, "lock") && has_command(device, "unlock");
    values.push(observed(
        "Locked",
        CapabilityKind::Lock,
        CapabilityValue::Boolean(state.eq_ignore_ascii_case("locked")),
        None,
        writable,
        vec![],
    ));
    values.push(observed(
        "Lock problem",
        CapabilityKind::Problem,
        CapabilityValue::Boolean(matches!(state.as_str(), "jammed" | "error" | "blocked")),
        None,
        false,
        vec![],
    ));
}

fn map_cover(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    if let Some(raw) = number_state(
        device,
        &[
            "core:ClosureState",
            "core:TargetClosureState",
            "core:OpenClosedState",
        ],
    ) {
        let position = 100.0 - raw.clamp(0.0, 100.0);
        values.push(observed(
            "Position",
            CapabilityKind::CoverPosition,
            CapabilityValue::Number(position),
            Some("%"),
            has_command(device, "setClosure"),
            vec![],
        ));
        if is_garage(device) {
            values.push(observed(
                "Garage door",
                CapabilityKind::GarageDoor,
                CapabilityValue::Boolean(position > 0.0),
                None,
                false,
                vec![],
            ));
        }
        let mut options = Vec::new();
        if any_command(device, &["open", "up", "deploy", "cycle"]) {
            options.push("open".into());
        }
        if any_command(device, &["close", "down", "undeploy", "cycle"]) {
            options.push("closed".into());
        }
        if has_command(device, "stop") {
            options.push("paused".into());
        }
        values.push(observed(
            "State",
            CapabilityKind::CoverState,
            CapabilityValue::Text(if position <= 0.0 { "closed" } else { "open" }.into()),
            None,
            !options.is_empty(),
            options,
        ));
    }
    if let Some(raw) = number_state(device, &["core:OrientationState"]) {
        values.push(observed(
            "Tilt",
            CapabilityKind::CoverTilt,
            CapabilityValue::Number(100.0 - raw.clamp(0.0, 100.0)),
            Some("%"),
            has_command(device, "setOrientation"),
            vec![],
        ));
    }
}

fn map_climate(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    if let Some(temperature) = first_number_matching(device, "TemperatureState", false) {
        values.push(observed(
            "Temperature",
            CapabilityKind::Temperature,
            CapabilityValue::Number(temperature),
            Some("°C"),
            false,
            vec![],
        ));
    }
    if let Some(target) = first_number_matching(device, "Target", true) {
        values.push(observed(
            "Target temperature",
            CapabilityKind::TargetTemperature,
            CapabilityValue::Number(target),
            Some("°C"),
            any_command(device, &["setTargetTemperature", "setTemperature"]),
            vec![],
        ));
    }
    if let Some(mode) = text_state(
        device,
        &[
            "core:OperatingModeState",
            "core:HeatingModeState",
            "core:OnOffState",
        ],
    ) {
        let normalized = match mode.to_ascii_lowercase().as_str() {
            "off" | "false" => "off",
            "auto" | "automatic" => "auto",
            _ => "heat",
        };
        let options = ["off", "heat", "auto"]
            .into_iter()
            .filter(|candidate| {
                command(
                    device,
                    &CapabilityKind::HvacMode,
                    &CapabilityValue::Text((*candidate).into()),
                )
                .is_some()
            })
            .map(str::to_owned)
            .collect::<Vec<_>>();
        values.push(observed(
            "Mode",
            CapabilityKind::HvacMode,
            CapabilityValue::Text(normalized.into()),
            None,
            !options.is_empty(),
            options,
        ));
    }
}

fn map_alarm(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    let intrusion = text_state(
        device,
        &["core:IntrusionState", "internal:IntrusionDetectedState"],
    )
    .is_some_and(|value| value.eq_ignore_ascii_case("detected"));
    let state = if intrusion {
        "triggered".into()
    } else {
        text_state(
            device,
            &[
                "internal:TargetAlarmModeState",
                "myfox:AlarmStatusState",
                "core:ActiveZonesState",
                "verisure:AlarmPanelMainArmTypeState",
            ],
        )
        .map(|value| normalize_alarm(&value))
        .unwrap_or("unknown")
        .into()
    };
    let options = [
        "disarmed",
        "armed_home",
        "armed_night",
        "armed_away",
        "triggered",
    ]
    .into_iter()
    .filter(|candidate| alarm_command(device, candidate).is_some())
    .map(str::to_owned)
    .collect::<Vec<_>>();
    values.push(observed(
        "Alarm",
        CapabilityKind::AlarmState,
        CapabilityValue::Text(state),
        None,
        !options.is_empty(),
        options,
    ));
}

fn map_siren(device: &DeviceSnapshot, values: &mut Vec<ObservedCapability>) {
    let on = text_state(device, &["core:OnOffState", "core:SirenState"]).is_some_and(|value| {
        matches!(
            value.to_ascii_lowercase().as_str(),
            "on" | "true" | "ringing"
        )
    });
    values.push(observed(
        "Siren",
        CapabilityKind::Siren,
        CapabilityValue::Boolean(on),
        None,
        any_command(device, &["on", "start"]) && any_command(device, &["off", "stop"]),
        vec![],
    ));
}

fn alarm_command(device: &DeviceSnapshot, state: &str) -> Option<Command> {
    match state {
        "disarmed" => advertised(device, &["disarm", "alarmOff"], vec![]),
        "armed_home" => advertised(device, &["armPartialDay"], vec![])
            .or_else(|| advertised(device, &["setTargetAlarmMode"], vec![json!("partial1")]))
            .or_else(|| advertised(device, &["alarmZoneOn"], vec![json!("A")])),
        "armed_night" => advertised(device, &["partial", "armPartialNight"], vec![])
            .or_else(|| advertised(device, &["setTargetAlarmMode"], vec![json!("partial2")]))
            .or_else(|| advertised(device, &["alarmZoneOn"], vec![json!("A,B")])),
        "armed_away" => advertised(device, &["arm"], vec![])
            .or_else(|| advertised(device, &["setTargetAlarmMode"], vec![json!("total")]))
            .or_else(|| advertised(device, &["alarmZoneOn"], vec![json!("A,B,C")])),
        "triggered" => advertised(device, &["alarmOn"], vec![]),
        _ => None,
    }
}

fn advertised(
    device: &DeviceSnapshot,
    candidates: &[&str],
    parameters: Vec<Value>,
) -> Option<Command> {
    let command = candidates.iter().find_map(|candidate| {
        device
            .definition
            .commands
            .iter()
            .find(|command| command.command_name.eq_ignore_ascii_case(candidate))
    })?;
    if command.nparams != parameters.len() {
        return None;
    }
    Some(Command {
        name: command.command_name.clone(),
        parameters,
    })
}

fn advertised_flexible(
    device: &DeviceSnapshot,
    candidates: &[&str],
    parameter: Value,
) -> Option<Command> {
    candidates.iter().find_map(|candidate| {
        let definition = device
            .definition
            .commands
            .iter()
            .find(|command| command.command_name.eq_ignore_ascii_case(candidate))?;
        let parameters = match definition.nparams {
            0 => vec![],
            1 => vec![parameter.clone()],
            _ => return None,
        };
        Some(Command {
            name: definition.command_name.clone(),
            parameters,
        })
    })
}

fn text_state(device: &DeviceSnapshot, names: &[&str]) -> Option<String> {
    let value = names
        .iter()
        .find_map(|name| {
            device
                .states
                .iter()
                .find(|state| state.name.eq_ignore_ascii_case(name))
        })?
        .value
        .clone();
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_bool().map(|value| value.to_string()))
}

fn number_state(device: &DeviceSnapshot, names: &[&str]) -> Option<f64> {
    names.iter().find_map(|name| {
        device
            .states
            .iter()
            .find(|state| state.name.eq_ignore_ascii_case(name))
            .and_then(|state| number(&state.value))
    })
}

fn first_number_matching(
    device: &DeviceSnapshot,
    needle: &str,
    require_target: bool,
) -> Option<f64> {
    device
        .states
        .iter()
        .find(|state| {
            state.name.contains(needle)
                && (!require_target || state.name.contains("Target"))
                && !state.name.contains("External")
        })
        .and_then(|state| number(&state.value))
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}

fn number_json(value: f64) -> Value {
    serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
}

fn normalize_alarm(value: &str) -> &'static str {
    match value.to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
        "off" | "disarmed" => "disarmed",
        "zone1" | "partial1" | "armed_day" => "armed_home",
        "zone2" | "partial" | "partial2" | "armed_night" => "armed_night",
        "total" | "armed" | "a,b,c" => "armed_away",
        "detected" | "triggered" => "triggered",
        _ => "unknown",
    }
}

fn has_command(device: &DeviceSnapshot, command: &str) -> bool {
    device
        .definition
        .commands
        .iter()
        .any(|value| value.command_name.eq_ignore_ascii_case(command))
}

fn any_command(device: &DeviceSnapshot, commands: &[&str]) -> bool {
    commands.iter().any(|command| has_command(device, command))
}

fn identity(device: &DeviceSnapshot) -> String {
    format!(
        "{} {} {}",
        device.definition.ui_class, device.definition.widget_name, device.controllable_name
    )
    .to_ascii_lowercase()
}

fn is_lock(device: &DeviceSnapshot) -> bool {
    identity(device).contains("lock")
}
fn is_garage(device: &DeviceSnapshot) -> bool {
    identity(device).contains("garage")
}
fn is_cover(device: &DeviceSnapshot) -> bool {
    [
        "shutter", "blind", "curtain", "awning", "screen", "window", "garage", "gate", "pergola",
    ]
    .iter()
    .any(|needle| identity(device).contains(needle))
}
fn is_climate(device: &DeviceSnapshot) -> bool {
    ["thermostat", "heater", "heating", "heatpump", "radiator"]
        .iter()
        .any(|needle| identity(device).contains(needle))
}
fn is_alarm(device: &DeviceSnapshot) -> bool {
    identity(device).contains("alarmcontroller") || identity(device).contains("alarm panel")
}
fn is_siren(device: &DeviceSnapshot) -> bool {
    identity(device).contains("siren")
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

#[cfg(test)]
mod tests {
    use super::*;

    fn device(widget: &str, states: Value, commands: &[(&str, usize)]) -> DeviceSnapshot {
        DeviceSnapshot {
            device_url: "io://1234/device".into(),
            available: true,
            enabled: true,
            label: "Device".into(),
            controllable_name: widget.into(),
            states: serde_json::from_value(states).unwrap(),
            definition: Definition {
                widget_name: widget.into(),
                ui_class: widget.into(),
                commands: commands
                    .iter()
                    .map(|(name, nparams)| CommandDefinition {
                        command_name: (*name).into(),
                        nparams: *nparams,
                    })
                    .collect(),
            },
        }
    }

    #[test]
    fn maps_inverted_cover_position_and_only_advertised_commands() {
        let device = device(
            "GarageDoor",
            json!([{"name":"core:ClosureState","value":25}]),
            &[("open", 0), ("close", 0), ("setClosure", 1)],
        );
        let values = observations(&device);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::CoverPosition
                    && value.value == CapabilityValue::Number(75.0))
        );
        assert_eq!(
            command(
                &device,
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(75.0)
            )
            .unwrap()
            .parameters,
            vec![json!(25.0)]
        );
        assert!(
            command(
                &device,
                &CapabilityKind::CoverState,
                &CapabilityValue::Text("paused".into())
            )
            .is_none()
        );
    }

    #[test]
    fn alarm_modes_follow_the_reported_controller_contract() {
        let device = device(
            "TSKAlarmController",
            json!([{"name":"internal:TargetAlarmModeState","value":"total"}]),
            &[("alarmOff", 0), ("setTargetAlarmMode", 1), ("alarmOn", 0)],
        );
        let values = observations(&device);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::AlarmState
                    && value.value == CapabilityValue::Text("armed_away".into()))
        );
        assert_eq!(
            command(
                &device,
                &CapabilityKind::AlarmState,
                &CapabilityValue::Text("armed_home".into())
            )
            .unwrap()
            .parameters,
            vec![json!("partial1")]
        );
    }

    #[test]
    fn unrelated_devices_are_not_claimed() {
        let device = device("Light", json!([]), &[("on", 0)]);
        assert!(!supported(&device));
    }
}
