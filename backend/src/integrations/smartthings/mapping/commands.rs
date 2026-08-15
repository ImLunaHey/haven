use serde_json::{Value, json};

use crate::domain::{CapabilityKind, CapabilityValue};

pub struct Command {
    pub component: String,
    pub capability: &'static str,
    pub command: &'static str,
    pub arguments: Vec<Value>,
}

pub fn command(
    kind: &CapabilityKind,
    capability_name: &str,
    value: &CapabilityValue,
) -> Option<Command> {
    let component = command_component(kind, capability_name);
    let command = match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(value)) => Command {
            component,
            capability: "switch",
            command: if *value { "on" } else { "off" },
            arguments: vec![],
        },
        (CapabilityKind::Brightness, CapabilityValue::Number(value)) => numeric_command(
            component,
            "switchLevel",
            "setLevel",
            value.clamp(0.0, 100.0),
        ),
        (CapabilityKind::ColorHue, CapabilityValue::Number(value)) => {
            numeric_command(component, "colorControl", "setHue", value.clamp(0.0, 100.0))
        }
        (CapabilityKind::ColorSaturation, CapabilityValue::Number(value)) => numeric_command(
            component,
            "colorControl",
            "setSaturation",
            value.clamp(0.0, 100.0),
        ),
        (CapabilityKind::ColorTemperature, CapabilityValue::Number(value)) => numeric_command(
            component,
            "colorTemperature",
            "setColorTemperature",
            value.clamp(1_500.0, 9_000.0),
        ),
        (CapabilityKind::Lock, CapabilityValue::Text(value)) => Command {
            component,
            capability: "lock",
            command: match value.as_str() {
                "locked" | "lock" => "lock",
                "unlocked" | "unlock" => "unlock",
                _ => return None,
            },
            arguments: vec![],
        },
        (CapabilityKind::CoverPosition, CapabilityValue::Number(value)) => numeric_command(
            component,
            "windowShadeLevel",
            "setShadeLevel",
            value.clamp(0.0, 100.0),
        ),
        (CapabilityKind::CoverState, CapabilityValue::Text(value)) => Command {
            component,
            capability: "windowShade",
            command: match value.as_str() {
                "open" | "opening" => "open",
                "closed" | "closing" => "close",
                "paused" => "pause",
                _ => return None,
            },
            arguments: vec![],
        },
        (CapabilityKind::TargetTemperature, CapabilityValue::Number(value)) => numeric_command(
            component,
            "thermostatHeatingSetpoint",
            "setHeatingSetpoint",
            *value,
        ),
        (CapabilityKind::HvacMode, CapabilityValue::Text(value)) => Command {
            component,
            capability: "thermostatMode",
            command: "setThermostatMode",
            arguments: vec![json!(value)],
        },
        (CapabilityKind::FanPercentage, CapabilityValue::Number(value)) => numeric_command(
            component,
            "fanSpeed",
            "setFanSpeed",
            value.clamp(0.0, 100.0),
        ),
        (CapabilityKind::Siren, CapabilityValue::Boolean(value)) => Command {
            component,
            capability: "alarm",
            command: if *value { "siren" } else { "off" },
            arguments: vec![],
        },
        _ => return None,
    };
    Some(command)
}

fn numeric_command(
    component: String,
    capability: &'static str,
    command: &'static str,
    value: f64,
) -> Command {
    Command {
        component,
        capability,
        command,
        arguments: vec![json!(value)],
    }
}

fn command_component(kind: &CapabilityKind, name: &str) -> String {
    let suffix = match kind {
        CapabilityKind::Switch => "switch",
        CapabilityKind::Brightness => "level",
        CapabilityKind::ColorHue => "hue",
        CapabilityKind::ColorSaturation => "saturation",
        CapabilityKind::ColorTemperature => "color temperature",
        CapabilityKind::Lock => "lock",
        CapabilityKind::CoverPosition => "shade level",
        CapabilityKind::CoverState => "window shade",
        CapabilityKind::TargetTemperature => "heating setpoint",
        CapabilityKind::HvacMode => "thermostat mode",
        CapabilityKind::FanPercentage => "fan speed",
        CapabilityKind::Siren => "alarm",
        _ => return "main".into(),
    };
    name.strip_suffix(&format!(" {suffix}"))
        .filter(|component| !component.is_empty())
        .unwrap_or("main")
        .to_owned()
}
