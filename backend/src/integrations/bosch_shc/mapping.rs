use serde_json::{Map, Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::DeviceSnapshot;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    ServiceState {
        device_id: String,
        service_id: String,
        state: Value,
    },
    IntrusionAction(&'static str, Option<Value>),
    WaterAlarmMute,
}

pub fn device_address(device: &DeviceSnapshot) -> String {
    format!("bosch-shc:{}", device.identity())
}

pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Connected",
        CapabilityKind::Connectivity,
        device.available,
        false,
    )];
    for service in device.services.values() {
        map_service(&service.id, &service.state, &mut output);
    }
    output
}

fn map_service(id: &str, state: &Value, output: &mut Vec<ObservedCapability>) {
    match id.to_ascii_lowercase().as_str() {
        "temperaturelevel" => push_number(
            output,
            state,
            "temperature",
            "Temperature",
            CapabilityKind::Temperature,
            "°C",
            false,
        ),
        "humiditylevel" => push_number(
            output,
            state,
            "humidity",
            "Humidity",
            CapabilityKind::Humidity,
            "%",
            false,
        ),
        "roomclimatecontrol" | "heatingcircuit" => climate(state, output),
        "valvetappet" => push_scaled(
            output,
            state,
            "position",
            "Valve position",
            CapabilityKind::ValvePosition,
            false,
        ),
        "shuttercontrol" | "blindscontrol" => cover(state, output),
        "shuttercontact" => contact(state, output),
        "waterleakagesensor" => leakage(state, output),
        "watersystem" | "watervalve" => water_valve(state, output),
        "powerswitch" => switch(state, output, "switchState", true),
        "binaryswitch" => switch(state, output, "on", true),
        "powermeter" => power(state, output),
        "batterylevel" => battery(state, output),
        "communicationquality" => communication(state, output),
        "alarm" | "smokedetectorcheck" => alarm(state, output),
        "outdoorsiren" => siren(state, output),
        "intrusionsystem" => intrusion(state, output),
        "wateralarmsystem" => water_alarm(state, output),
        _ => {}
    }
}

fn climate(state: &Value, output: &mut Vec<ObservedCapability>) {
    push_number(
        output,
        state,
        "setpointTemperature",
        "Target temperature",
        CapabilityKind::TargetTemperature,
        "°C",
        true,
    );
    if let Some(mode) = text_at(state, "operationMode") {
        output.push(text(
            "HVAC mode",
            CapabilityKind::HvacMode,
            mode.to_ascii_lowercase(),
            true,
            vec!["automatic".into(), "manual".into()],
        ));
    }
    if let Some(demand) = bool_at(state, "hasDemand") {
        output.push(text(
            "HVAC action",
            CapabilityKind::HvacAction,
            if demand { "heating" } else { "idle" }.into(),
            false,
            vec![],
        ));
    }
    for (key, name) in [
        ("boostMode", "Boost"),
        ("summerMode", "Summer mode"),
        ("low", "Low mode"),
    ] {
        if let Some(enabled) = bool_at(state, key) {
            output.push(boolean(name, CapabilityKind::Switch, enabled, true));
        }
    }
}

fn cover(state: &Value, output: &mut Vec<ObservedCapability>) {
    push_scaled(
        output,
        state,
        "level",
        "Position",
        CapabilityKind::CoverPosition,
        true,
    );
    push_scaled(
        output,
        state,
        "tilt",
        "Tilt",
        CapabilityKind::CoverTilt,
        true,
    );
    if let Some(status) = text_at(state, "operationState") {
        output.push(text(
            "Cover state",
            CapabilityKind::CoverState,
            status.to_ascii_lowercase(),
            true,
            vec!["open".into(), "close".into(), "stop".into()],
        ));
    }
}

fn contact(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "value").or_else(|| text_at(state, "state")) {
        output.push(boolean(
            "Contact",
            CapabilityKind::Contact,
            value.eq_ignore_ascii_case("OPEN"),
            false,
        ));
    }
}

fn leakage(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "state").or_else(|| text_at(state, "value")) {
        output.push(boolean(
            "Leak detected",
            CapabilityKind::MoistureDetected,
            value.contains("LEAKAGE") || value.contains("DETECTED"),
            false,
        ));
    }
}

fn water_valve(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(open) = bool_at(state, "open") {
        output.push(boolean("Water valve", CapabilityKind::Water, open, true));
    }
    push_scaled(
        output,
        state,
        "position",
        "Valve position",
        CapabilityKind::ValvePosition,
        true,
    );
}

fn switch(state: &Value, output: &mut Vec<ObservedCapability>, key: &str, writable: bool) {
    let value = bool_at(state, key)
        .or_else(|| text_at(state, key).map(|value| value.eq_ignore_ascii_case("ON")));
    if let Some(value) = value {
        output.push(boolean("Switch", CapabilityKind::Switch, value, writable));
    }
}

fn power(state: &Value, output: &mut Vec<ObservedCapability>) {
    push_number(
        output,
        state,
        "powerConsumption",
        "Power",
        CapabilityKind::Power,
        "W",
        false,
    );
    push_number(
        output,
        state,
        "energyConsumption",
        "Energy",
        CapabilityKind::Energy,
        "Wh",
        false,
    );
}

fn battery(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(level) = number_at(state, "batteryLevel") {
        output.push(number(
            "Battery",
            CapabilityKind::Battery,
            level,
            "%",
            false,
        ));
    } else if let Some(level) = text_at(state, "batteryLevel") {
        output.push(boolean(
            "Battery low",
            CapabilityKind::BatteryLow,
            level.contains("LOW"),
            false,
        ));
    }
}

fn communication(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(quality) = text_at(state, "quality") {
        output.push(text(
            "Signal",
            CapabilityKind::Enumeration,
            quality,
            false,
            vec![],
        ));
    }
}

fn alarm(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "value").or_else(|| text_at(state, "state")) {
        let active = !matches!(value.as_str(), "ALARM_OFF" | "IDLE" | "NO_ALARM" | "OK");
        let kind = if value.contains("SMOKE") {
            CapabilityKind::Smoke
        } else {
            CapabilityKind::Safety
        };
        output.push(boolean("Alarm", kind, active, false));
    }
}

fn siren(state: &Value, output: &mut Vec<ObservedCapability>) {
    let active = bool_at(state, "acousticAlarmOn").unwrap_or(false)
        || bool_at(state, "visualAlarmOn").unwrap_or(false);
    output.push(boolean("Siren", CapabilityKind::Siren, active, false));
    if let Some(tamper) = bool_at(state, "tamperActivated") {
        output.push(boolean("Tamper", CapabilityKind::Tamper, tamper, false));
    }
}

fn intrusion(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = state.pointer("/armingState/state").and_then(Value::as_str) {
        let mapped = match value {
            "SYSTEM_DISARMED" => "disarmed",
            "SYSTEM_ARMED" => "armed_away",
            "SYSTEM_ARMING" => "arming",
            other => other,
        };
        output.push(text(
            "Alarm panel",
            CapabilityKind::AlarmState,
            mapped.into(),
            true,
            vec!["disarmed".into(), "armed_home".into(), "armed_away".into()],
        ));
    }
    if let Some(value) = state.pointer("/alarmState/value").and_then(Value::as_str) {
        output.push(boolean(
            "Alarm active",
            CapabilityKind::Safety,
            !matches!(value, "ALARM_OFF"),
            false,
        ));
    }
}

fn water_alarm(state: &Value, output: &mut Vec<ObservedCapability>) {
    if let Some(value) = text_at(state, "state").or_else(|| text_at(state, "value")) {
        output.push(boolean(
            "Water alarm",
            CapabilityKind::MoistureDetected,
            !matches!(value.as_str(), "NO_ALARM" | "ALARM_OFF" | "IDLE"),
            false,
        ));
    }
}

pub fn command(
    device: &DeviceSnapshot,
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    if device.id == "intrusion-system" && *kind == CapabilityKind::AlarmState {
        let CapabilityValue::Text(mode) = value else {
            return None;
        };
        return match mode.as_str() {
            "disarmed" => Some(Command::IntrusionAction("disarm", None)),
            "armed_home" => Some(Command::IntrusionAction(
                "arm",
                Some(json!({"@type":"armRequest","profileId":"1"})),
            )),
            "armed_away" => Some(Command::IntrusionAction(
                "arm",
                Some(json!({"@type":"armRequest","profileId":"0"})),
            )),
            _ => None,
        };
    }
    for service in device.services.values() {
        let id = service.id.to_ascii_lowercase();
        let mut patch = Map::new();
        match (id.as_str(), name, kind, value) {
            ("powerswitch", _, CapabilityKind::Switch, CapabilityValue::Boolean(on)) => {
                patch.insert("switchState".into(), json!(if *on { "ON" } else { "OFF" }));
            }
            ("binaryswitch", _, CapabilityKind::Switch, CapabilityValue::Boolean(on)) => {
                patch.insert("on".into(), json!(on));
            }
            (
                "roomclimatecontrol" | "heatingcircuit",
                "Target temperature",
                CapabilityKind::TargetTemperature,
                CapabilityValue::Number(value),
            ) if (5.0..=35.0).contains(value) => {
                patch.insert("setpointTemperature".into(), json!(value));
            }
            (
                "roomclimatecontrol" | "heatingcircuit",
                "HVAC mode",
                CapabilityKind::HvacMode,
                CapabilityValue::Text(mode),
            ) if matches!(mode.as_str(), "automatic" | "manual") => {
                patch.insert("operationMode".into(), json!(mode.to_ascii_uppercase()));
            }
            (
                "roomclimatecontrol" | "heatingcircuit",
                "Boost" | "Summer mode" | "Low mode",
                CapabilityKind::Switch,
                CapabilityValue::Boolean(on),
            ) => {
                let key = match name {
                    "Boost" => "boostMode",
                    "Summer mode" => "summerMode",
                    _ => "low",
                };
                patch.insert(key.into(), json!(on));
            }
            (
                "shuttercontrol" | "blindscontrol",
                "Position",
                CapabilityKind::CoverPosition,
                CapabilityValue::Number(value),
            ) if (0.0..=100.0).contains(value) => {
                patch.insert("level".into(), json!(value / 100.0));
            }
            (
                "shuttercontrol" | "blindscontrol",
                "Tilt",
                CapabilityKind::CoverTilt,
                CapabilityValue::Number(value),
            ) if (0.0..=100.0).contains(value) => {
                patch.insert("tilt".into(), json!(value / 100.0));
            }
            (
                "shuttercontrol" | "blindscontrol",
                "Cover state",
                CapabilityKind::CoverState,
                CapabilityValue::Text(action),
            ) if action == "open" => {
                patch.insert("level".into(), json!(1.0));
            }
            (
                "shuttercontrol" | "blindscontrol",
                "Cover state",
                CapabilityKind::CoverState,
                CapabilityValue::Text(action),
            ) if action == "close" => {
                patch.insert("level".into(), json!(0.0));
            }
            (
                "watervalve" | "watersystem",
                "Water valve",
                CapabilityKind::Water,
                CapabilityValue::Boolean(open),
            ) => {
                patch.insert("open".into(), json!(open));
            }
            (
                "watervalve" | "watersystem",
                "Valve position",
                CapabilityKind::ValvePosition,
                CapabilityValue::Number(value),
            ) if (0.0..=100.0).contains(value) => {
                patch.insert("position".into(), json!(value / 100.0));
            }
            _ => continue,
        }
        if let Some(state_type) = service.state.get("@type") {
            patch.insert("@type".into(), state_type.clone());
        }
        return Some(Command::ServiceState {
            device_id: device.id.clone(),
            service_id: service.id.clone(),
            state: Value::Object(patch),
        });
    }
    None
}

fn push_number(
    output: &mut Vec<ObservedCapability>,
    state: &Value,
    key: &str,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
    writable: bool,
) {
    if let Some(value) = number_at(state, key) {
        output.push(number(name, kind, value, unit, writable));
    }
}
fn push_scaled(
    output: &mut Vec<ObservedCapability>,
    state: &Value,
    key: &str,
    name: &str,
    kind: CapabilityKind,
    writable: bool,
) {
    if let Some(value) = number_at(state, key) {
        output.push(number(
            name,
            kind,
            if value <= 1.0 { value * 100.0 } else { value },
            "%",
            writable,
        ));
    }
}
fn number_at(state: &Value, key: &str) -> Option<f64> {
    state
        .get(key)
        .and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
        .filter(|value| value.is_finite())
}
fn bool_at(state: &Value, key: &str) -> Option<bool> {
    state.get(key).and_then(Value::as_bool)
}
fn text_at(state: &Value, key: &str) -> Option<String> {
    state.get(key)?.as_str().map(str::to_owned)
}
fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    observed(
        name,
        kind,
        CapabilityValue::Boolean(value),
        None,
        writable,
        vec![],
    )
}
fn number(
    name: &str,
    kind: CapabilityKind,
    value: f64,
    unit: &str,
    writable: bool,
) -> ObservedCapability {
    observed(
        name,
        kind,
        CapabilityValue::Number(value),
        Some(unit.into()),
        writable,
        vec![],
    )
}
fn text(
    name: &str,
    kind: CapabilityKind,
    value: String,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    observed(
        name,
        kind,
        CapabilityValue::Text(value),
        None,
        writable,
        options,
    )
}
fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<String>,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit,
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::bosch_shc::ServiceSnapshot;
    use serde_json::json;
    use std::collections::HashMap;

    fn device(services: Vec<(&str, Value)>) -> DeviceSnapshot {
        DeviceSnapshot {
            controller_config_id: "home".into(),
            controller_identity: "shc".into(),
            id: "one".into(),
            name: "Office".into(),
            model: None,
            serial: None,
            available: true,
            services: services
                .into_iter()
                .map(|(id, state)| {
                    (
                        id.into(),
                        ServiceSnapshot {
                            id: id.into(),
                            state,
                        },
                    )
                })
                .collect::<HashMap<_, _>>(),
        }
    }

    #[test]
    fn maps_and_commands_climate_and_cover() {
        let thermostat = device(vec![(
            "RoomClimateControl",
            json!({"@type":"roomClimateControlState","setpointTemperature":20.5,"operationMode":"AUTOMATIC","hasDemand":true}),
        )]);
        let values = observations(&thermostat);
        assert!(
            values
                .iter()
                .any(|item| item.kind == CapabilityKind::TargetTemperature && item.writable)
        );
        assert!(matches!(
            command(
                &thermostat,
                "Target temperature",
                &CapabilityKind::TargetTemperature,
                &CapabilityValue::Number(21.0)
            ),
            Some(Command::ServiceState { .. })
        ));
        let blind = device(vec![(
            "ShutterControl",
            json!({"@type":"shutterControlState","level":0.25,"operationState":"STOPPED"}),
        )]);
        assert!(
            observations(&blind)
                .iter()
                .any(|item| item.kind == CapabilityKind::CoverPosition
                    && item.value == CapabilityValue::Number(25.0))
        );
    }

    #[test]
    fn outdoor_siren_is_observable_but_not_directly_writable() {
        let siren = device(vec![(
            "OutdoorSiren",
            json!({"acousticAlarmOn":true,"tamperActivated":false}),
        )]);
        let values = observations(&siren);
        assert!(
            values
                .iter()
                .any(|item| item.kind == CapabilityKind::Siren && !item.writable)
        );
        assert!(
            command(
                &siren,
                "Siren",
                &CapabilityKind::Siren,
                &CapabilityValue::Boolean(false)
            )
            .is_none()
        );
    }
}
