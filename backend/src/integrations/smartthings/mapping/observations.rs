use serde_json::{Map, Value};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub fn from_status(status: &Value, online: bool) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Cloud connectivity",
        CapabilityKind::Connectivity,
        online,
        false,
    )];
    let Some(components) = status.get("components").and_then(Value::as_object) else {
        return output;
    };
    for (component, statuses) in components {
        if let Some(statuses) = statuses.as_object() {
            map_component(component, statuses, &mut output);
        }
    }
    output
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
