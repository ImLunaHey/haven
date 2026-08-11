use super::{boolean, number};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;

pub(super) fn temperature(status: &Value) -> Vec<ObservedCapability> {
    number(
        status,
        "tC",
        "Temperature",
        CapabilityKind::Temperature,
        "°C",
    )
    .into_iter()
    .collect()
}

pub(super) fn humidity(status: &Value) -> Vec<ObservedCapability> {
    number(status, "rh", "Humidity", CapabilityKind::Humidity, "%")
        .into_iter()
        .collect()
}

pub(super) fn illuminance(status: &Value) -> Vec<ObservedCapability> {
    number(
        status,
        "lux",
        "Illuminance",
        CapabilityKind::Illuminance,
        "lx",
    )
    .into_iter()
    .collect()
}

pub(super) fn input(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(boolean(
        status,
        "state",
        "Input",
        CapabilityKind::GenericBoolean,
        false,
    ));
    values.extend(number(
        status,
        "percent",
        "Input",
        CapabilityKind::LoadPercentage,
        "%",
    ));
    if let Some(event) = status.get("event").and_then(Value::as_str) {
        values.push(ObservedCapability {
            name: Some("Button event".into()),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text(event.into()),
            unit: None,
            writable: false,
            options: vec![
                "single_push".into(),
                "double_push".into(),
                "triple_push".into(),
                "long_push".into(),
            ],
        });
    }
    values
}

pub(super) fn alarm(status: &Value, kind: CapabilityKind) -> Vec<ObservedCapability> {
    boolean(status, "alarm", "Alarm", kind, false)
        .into_iter()
        .collect()
}

pub(super) fn system(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(number(
        status,
        "uptime",
        "Uptime",
        CapabilityKind::Uptime,
        "s",
    ));
    values.extend(number(
        status,
        "ram_free",
        "Free memory",
        CapabilityKind::MemoryUsage,
        "B",
    ));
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
    values
}

pub(super) fn network(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(number(
        status,
        "rssi",
        "Signal",
        CapabilityKind::SignalStrength,
        "dBm",
    ));
    if let Some(ip) = status
        .get("sta_ip")
        .and_then(Value::as_str)
        .or_else(|| status.get("ip").and_then(Value::as_str))
    {
        values.push(ObservedCapability {
            name: Some("IP address".into()),
            kind: CapabilityKind::Text,
            value: CapabilityValue::Text(ip.into()),
            unit: None,
            writable: false,
            options: Vec::new(),
        });
    }
    values
}
