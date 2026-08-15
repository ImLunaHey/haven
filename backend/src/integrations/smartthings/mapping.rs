use serde_json::{Map, Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::client::DeviceSnapshot;

pub struct Command {
    pub component: String,
    pub capability: &'static str,
    pub command: &'static str,
    pub arguments: Vec<Value>,
}

pub fn device_address(device_id: &str) -> String {
    format!("smartthings:{device_id}")
}

pub fn observations(snapshot: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Cloud connectivity",
        CapabilityKind::Connectivity,
        snapshot.online,
        false,
    )];
    let Some(components) = snapshot.status.get("components").and_then(Value::as_object) else {
        return output;
    };
    for (component, statuses) in components {
        let Some(statuses) = statuses.as_object() else {
            continue;
        };
        map_component(component, statuses, &mut output);
    }
    output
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

fn map_component(
    component: &str,
    statuses: &Map<String, Value>,
    output: &mut Vec<ObservedCapability>,
) {
    add_boolean(
        output,
        component,
        statuses,
        "switch",
        "switch",
        CapabilityKind::Switch,
        true,
        |value| value == "on",
    );
    add_number(
        output,
        component,
        statuses,
        "switchLevel",
        "level",
        CapabilityKind::Brightness,
        Some("%"),
        true,
    );
    add_number(
        output,
        component,
        statuses,
        "colorControl",
        "hue",
        CapabilityKind::ColorHue,
        Some("%"),
        true,
    );
    add_number(
        output,
        component,
        statuses,
        "colorControl",
        "saturation",
        CapabilityKind::ColorSaturation,
        Some("%"),
        true,
    );
    add_number(
        output,
        component,
        statuses,
        "colorTemperature",
        "colorTemperature",
        CapabilityKind::ColorTemperature,
        Some("K"),
        true,
    );
    add_number(
        output,
        component,
        statuses,
        "temperatureMeasurement",
        "temperature",
        CapabilityKind::Temperature,
        None,
        false,
    );
    add_number(
        output,
        component,
        statuses,
        "relativeHumidityMeasurement",
        "humidity",
        CapabilityKind::Humidity,
        Some("%"),
        false,
    );
    add_number(
        output,
        component,
        statuses,
        "battery",
        "battery",
        CapabilityKind::Battery,
        Some("%"),
        false,
    );
    add_boolean(
        output,
        component,
        statuses,
        "contactSensor",
        "contact",
        CapabilityKind::Contact,
        false,
        |value| value == "open",
    );
    add_boolean(
        output,
        component,
        statuses,
        "motionSensor",
        "motion",
        CapabilityKind::Motion,
        false,
        |value| value == "active",
    );
    add_boolean(
        output,
        component,
        statuses,
        "presenceSensor",
        "presence",
        CapabilityKind::Presence,
        false,
        |value| value == "present",
    );
    add_number(
        output,
        component,
        statuses,
        "powerMeter",
        "power",
        CapabilityKind::Power,
        None,
        false,
    );
    add_number(
        output,
        component,
        statuses,
        "energyMeter",
        "energy",
        CapabilityKind::Energy,
        None,
        false,
    );
    add_text(
        output,
        component,
        statuses,
        "lock",
        "lock",
        CapabilityKind::Lock,
        true,
        &["locked", "unlocked"],
    );
    add_number(
        output,
        component,
        statuses,
        "windowShadeLevel",
        "shadeLevel",
        CapabilityKind::CoverPosition,
        Some("%"),
        true,
    );
    add_text(
        output,
        component,
        statuses,
        "windowShade",
        "windowShade",
        CapabilityKind::CoverState,
        true,
        &["open", "closed", "opening", "closing", "paused"],
    );
    add_number(
        output,
        component,
        statuses,
        "thermostatHeatingSetpoint",
        "heatingSetpoint",
        CapabilityKind::TargetTemperature,
        None,
        true,
    );
    add_text(
        output,
        component,
        statuses,
        "thermostatMode",
        "thermostatMode",
        CapabilityKind::HvacMode,
        true,
        &["off", "heat", "cool", "auto", "emergency heat"],
    );
    add_text(
        output,
        component,
        statuses,
        "thermostatOperatingState",
        "thermostatOperatingState",
        CapabilityKind::HvacAction,
        false,
        &[],
    );
    add_number(
        output,
        component,
        statuses,
        "fanSpeed",
        "fanSpeed",
        CapabilityKind::FanPercentage,
        Some("%"),
        true,
    );
    add_text(
        output,
        component,
        statuses,
        "alarm",
        "alarm",
        CapabilityKind::AlarmState,
        false,
        &["off", "strobe", "siren", "both"],
    );
    add_number(
        output,
        component,
        statuses,
        "illuminanceMeasurement",
        "illuminance",
        CapabilityKind::Illuminance,
        Some("lx"),
        false,
    );
    add_boolean(
        output,
        component,
        statuses,
        "smokeDetector",
        "smoke",
        CapabilityKind::Smoke,
        false,
        |value| value == "detected",
    );
    add_boolean(
        output,
        component,
        statuses,
        "carbonMonoxideDetector",
        "carbonMonoxide",
        CapabilityKind::CarbonMonoxide,
        false,
        |value| value == "detected",
    );
    add_boolean(
        output,
        component,
        statuses,
        "waterSensor",
        "water",
        CapabilityKind::Water,
        false,
        |value| value == "wet",
    );
}

fn status<'a>(
    statuses: &'a Map<String, Value>,
    capability: &str,
    attribute: &str,
) -> Option<&'a Value> {
    statuses.get(capability)?.get(attribute)
}

fn status_value<'a>(
    statuses: &'a Map<String, Value>,
    capability: &str,
    attribute: &str,
) -> Option<&'a Value> {
    status(statuses, capability, attribute)?.get("value")
}

fn unit(
    statuses: &Map<String, Value>,
    capability: &str,
    attribute: &str,
    fallback: Option<&str>,
) -> Option<String> {
    status(statuses, capability, attribute)
        .and_then(|value| value.get("unit"))
        .and_then(Value::as_str)
        .or(fallback)
        .map(str::to_owned)
}

#[allow(clippy::too_many_arguments)]
fn add_number(
    output: &mut Vec<ObservedCapability>,
    component: &str,
    statuses: &Map<String, Value>,
    capability: &str,
    attribute: &str,
    kind: CapabilityKind,
    fallback_unit: Option<&str>,
    writable: bool,
) {
    let Some(value) = status_value(statuses, capability, attribute).and_then(Value::as_f64) else {
        return;
    };
    output.push(ObservedCapability {
        name: Some(name(component, attribute)),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit(statuses, capability, attribute, fallback_unit),
        writable,
        options: vec![],
    });
}

#[allow(clippy::too_many_arguments)]
fn add_boolean(
    output: &mut Vec<ObservedCapability>,
    component: &str,
    statuses: &Map<String, Value>,
    capability: &str,
    attribute: &str,
    kind: CapabilityKind,
    writable: bool,
    convert: impl FnOnce(&str) -> bool,
) {
    let Some(value) = status_value(statuses, capability, attribute).and_then(Value::as_str) else {
        return;
    };
    output.push(boolean(
        &name(component, attribute),
        kind,
        convert(value),
        writable,
    ));
}

#[allow(clippy::too_many_arguments)]
fn add_text(
    output: &mut Vec<ObservedCapability>,
    component: &str,
    statuses: &Map<String, Value>,
    capability: &str,
    attribute: &str,
    kind: CapabilityKind,
    writable: bool,
    options: &[&str],
) {
    let Some(value) = status_value(statuses, capability, attribute).and_then(Value::as_str) else {
        return;
    };
    output.push(ObservedCapability {
        name: Some(name(component, attribute)),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable,
        options: options.iter().map(|value| (*value).into()).collect(),
    });
}

fn name(component: &str, attribute: &str) -> String {
    let words = attribute
        .chars()
        .enumerate()
        .flat_map(|(index, character)| {
            if index > 0 && character.is_ascii_uppercase() {
                vec![' ', character.to_ascii_lowercase()]
            } else {
                vec![character]
            }
        })
        .collect::<String>();
    if component == "main" {
        words
    } else {
        format!("{component} {words}")
    }
}

fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::smartthings::client::{Device, DeviceSnapshot};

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
        assert!(
            observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Switch
                    && item.value == CapabilityValue::Boolean(true)
                    && item.writable)
        );
        assert!(
            observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Power
                    && item.value == CapabilityValue::Number(42.5))
        );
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
