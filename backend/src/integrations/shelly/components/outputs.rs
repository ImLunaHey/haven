use super::{boolean, number};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;

pub(super) fn switch(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(boolean(
        status,
        "output",
        "Power",
        CapabilityKind::Switch,
        true,
    ));
    power_values(status, &mut values);
    values
}

pub(super) fn light(status: &Value) -> Vec<ObservedCapability> {
    let mut values = switch(status);
    if let Some(mut brightness) = number(
        status,
        "brightness",
        "Brightness",
        CapabilityKind::Brightness,
        "%",
    ) {
        brightness.writable = true;
        values.push(brightness);
    }
    if let Some(mut temperature) = number(
        status,
        "temp",
        "Colour temperature",
        CapabilityKind::ColorTemperature,
        "K",
    ) {
        temperature.writable = true;
        values.push(temperature);
    }
    values
}

pub(super) fn cover(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    if let Some(mut position) = number(
        status,
        "current_pos",
        "Position",
        CapabilityKind::CoverPosition,
        "%",
    ) {
        position.writable = true;
        values.push(position);
    }
    if let Some(state) = status.get("state").and_then(Value::as_str) {
        values.push(ObservedCapability {
            name: Some("State".into()),
            kind: CapabilityKind::CoverState,
            value: CapabilityValue::Text(state.into()),
            unit: None,
            writable: false,
            options: vec![
                "open".into(),
                "closed".into(),
                "opening".into(),
                "closing".into(),
                "stopped".into(),
                "calibrating".into(),
            ],
        });
    }
    power_values(status, &mut values);
    values
}

fn power_values(status: &Value, values: &mut Vec<ObservedCapability>) {
    values.extend(number(
        status,
        "apower",
        "Power",
        CapabilityKind::Power,
        "W",
    ));
    values.extend(number(
        status,
        "voltage",
        "Voltage",
        CapabilityKind::Voltage,
        "V",
    ));
    values.extend(number(
        status,
        "current",
        "Current",
        CapabilityKind::Current,
        "A",
    ));
    values.extend(number(
        status,
        "freq",
        "Frequency",
        CapabilityKind::Frequency,
        "Hz",
    ));
    values.extend(number(
        status,
        "pf",
        "Power factor",
        CapabilityKind::PowerFactor,
        "",
    ));
    if let Some(total) = status.pointer("/aenergy/total").and_then(Value::as_f64) {
        values.push(ObservedCapability {
            name: Some("Energy".into()),
            kind: CapabilityKind::Energy,
            value: CapabilityValue::Number(total),
            unit: Some("Wh".into()),
            writable: false,
            options: Vec::new(),
        });
    }
    if let Some(temperature) = status.pointer("/temperature/tC").and_then(Value::as_f64) {
        values.push(ObservedCapability {
            name: Some("Device temperature".into()),
            kind: CapabilityKind::Temperature,
            value: CapabilityValue::Number(temperature),
            unit: Some("°C".into()),
            writable: false,
            options: Vec::new(),
        });
    }
}
