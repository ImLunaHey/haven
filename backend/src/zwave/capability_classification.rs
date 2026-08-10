use serde_json::Value;

use crate::domain::CapabilityKind;

pub(super) struct Input<'a> {
    pub(super) description: &'a str,
    pub(super) unit: &'a str,
    pub(super) event: bool,
    pub(super) stateful: bool,
    pub(super) value_type: &'a str,
    pub(super) value: &'a Value,
}

pub(super) fn classify(input: &Input<'_>) -> Option<CapabilityKind> {
    classify_event(input)
        .or_else(|| classify_environment(input))
        .or_else(|| classify_safety(input))
        .or_else(|| classify_actuator(input))
        .or_else(|| classify_energy(input))
        .or_else(|| fallback_kind(input))
}

fn classify_event(input: &Input<'_>) -> Option<CapabilityKind> {
    let scene_event = [
        "central scene",
        "scene event",
        "keypad button",
        "button press",
    ]
    .iter()
    .any(|needle| input.description.contains(needle));
    (input.event || !input.stateful || scene_event).then_some(CapabilityKind::ButtonEvent)
}

fn classify_environment(input: &Input<'_>) -> Option<CapabilityKind> {
    let contains = |needles: &[&str]| {
        needles
            .iter()
            .any(|needle| input.description.contains(needle))
    };
    if contains(&[
        "target temperature",
        "heating setpoint",
        "cooling setpoint",
        "thermostat setpoint",
    ]) {
        return Some(CapabilityKind::TargetTemperature);
    }
    if contains(&["temperature", "air temperature", "water temperature"])
        || matches!(input.unit, "°c" | "°f" | "c" | "f")
    {
        return Some(CapabilityKind::Temperature);
    }
    if contains(&["relative humidity", "humidity"]) {
        return Some(CapabilityKind::Humidity);
    }
    if contains(&["illuminance", "luminance", "lux"]) || input.unit == "lx" {
        return Some(CapabilityKind::Illuminance);
    }
    if contains(&["carbon dioxide", "co2"]) {
        return Some(CapabilityKind::CarbonDioxide);
    }
    if contains(&["carbon monoxide", "co alarm"]) {
        return Some(CapabilityKind::CarbonMonoxide);
    }
    if contains(&["volatile organic", "voc"]) {
        return Some(CapabilityKind::VolatileOrganicCompounds);
    }
    if contains(&["pm2.5", "pm 2.5"]) {
        return Some(CapabilityKind::Pm25);
    }
    contains(&["air quality", "aqi"]).then_some(CapabilityKind::AirQuality)
}

fn classify_safety(input: &Input<'_>) -> Option<CapabilityKind> {
    let contains = |needles: &[&str]| {
        needles
            .iter()
            .any(|needle| input.description.contains(needle))
    };
    [
        (
            &["water leak", "leak detected", "water alarm"][..],
            CapabilityKind::MoistureDetected,
        ),
        (&["smoke", "fire alarm"][..], CapabilityKind::Smoke),
        (
            &["motion", "home security motion"][..],
            CapabilityKind::Motion,
        ),
        (&["occupancy", "presence"][..], CapabilityKind::Occupancy),
        (
            &["contact", "door open", "window open", "access control door"][..],
            CapabilityKind::Contact,
        ),
        (&["tamper"][..], CapabilityKind::Tamper),
        (
            &["battery low", "low battery"][..],
            CapabilityKind::BatteryLow,
        ),
    ]
    .into_iter()
    .find_map(|(needles, kind)| contains(needles).then_some(kind))
}

fn classify_actuator(input: &Input<'_>) -> Option<CapabilityKind> {
    let contains = |needles: &[&str]| {
        needles
            .iter()
            .any(|needle| input.description.contains(needle))
    };
    if contains(&["battery level", "battery"]) && (input.unit == "%" || input.value.is_number()) {
        return Some(CapabilityKind::Battery);
    }
    if contains(&["door lock", "locked", "lock state"]) {
        return Some(CapabilityKind::Lock);
    }
    if contains(&[
        "cover",
        "blind",
        "shade",
        "barrier",
        "window covering",
        "position",
    ]) && input.unit == "%"
    {
        return Some(CapabilityKind::CoverPosition);
    }
    if contains(&["fan mode", "fan state"]) {
        return Some(CapabilityKind::Fan);
    }
    if contains(&["fan speed", "fan level"]) {
        return Some(CapabilityKind::FanPercentage);
    }
    if contains(&["thermostat mode", "hvac mode"]) {
        return Some(CapabilityKind::HvacMode);
    }
    if contains(&["multilevel switch", "dimmer", "brightness", "current value"])
        && input.unit == "%"
    {
        return Some(CapabilityKind::Brightness);
    }
    if contains(&[
        "binary switch",
        "switch state",
        "target value",
        "current value",
    ]) && (input.value.is_boolean() || input.value.is_number())
    {
        return Some(CapabilityKind::Switch);
    }
    None
}

fn classify_energy(input: &Input<'_>) -> Option<CapabilityKind> {
    let contains = |needles: &[&str]| {
        needles
            .iter()
            .any(|needle| input.description.contains(needle))
    };
    if contains(&["active power", "power consumption", "electric power"]) || input.unit == "w" {
        return Some(CapabilityKind::Power);
    }
    if contains(&["energy consumption", "electric energy"]) || matches!(input.unit, "kwh" | "wh") {
        return Some(CapabilityKind::Energy);
    }
    if contains(&["voltage"]) || input.unit == "v" {
        return Some(CapabilityKind::Voltage);
    }
    if contains(&["electric current", "current measurement"]) || input.unit == "a" {
        return Some(CapabilityKind::Current);
    }
    (contains(&["frequency"]) || input.unit == "hz").then_some(CapabilityKind::Frequency)
}

fn fallback_kind(input: &Input<'_>) -> Option<CapabilityKind> {
    match input.value_type {
        "boolean" => Some(CapabilityKind::GenericBoolean),
        "number" => Some(CapabilityKind::Count),
        "string" => Some(CapabilityKind::Text),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn transient_events_take_precedence_over_sensor_descriptions() {
        let value = json!(22.0);
        let input = Input {
            description: "central scene temperature",
            unit: "°c",
            event: true,
            stateful: false,
            value_type: "number",
            value: &value,
        };
        assert_eq!(classify(&input), Some(CapabilityKind::ButtonEvent));
    }
}
