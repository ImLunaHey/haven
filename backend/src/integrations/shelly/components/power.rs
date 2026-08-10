use super::{boolean, number};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;

pub(super) fn device_power(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    if let Some(battery) = status.get("battery") {
        values.extend(number(
            battery,
            "percent",
            "Battery",
            CapabilityKind::Battery,
            "%",
        ));
        values.extend(number(
            battery,
            "V",
            "Battery voltage",
            CapabilityKind::Voltage,
            "V",
        ));
    }
    if let Some(external) = status.get("external") {
        values.extend(boolean(
            external,
            "present",
            "External power",
            CapabilityKind::PowerDetected,
            false,
        ));
    }
    values
}

pub(super) fn meter(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    for (fields, name, kind, unit) in [
        (
            &["apower", "act_power", "total_act_power"][..],
            "Power",
            CapabilityKind::Power,
            "W",
        ),
        (
            &["voltage", "avg_voltage"][..],
            "Voltage",
            CapabilityKind::Voltage,
            "V",
        ),
        (
            &["current", "total_current"][..],
            "Current",
            CapabilityKind::Current,
            "A",
        ),
        (&["freq"][..], "Frequency", CapabilityKind::Frequency, "Hz"),
        (&["pf"][..], "Power factor", CapabilityKind::PowerFactor, ""),
    ] {
        if let Some(observation) = fields
            .iter()
            .find_map(|field| number(status, field, name, kind.clone(), unit))
        {
            values.push(observation);
        }
    }
    let total = status
        .pointer("/aenergy/total")
        .and_then(Value::as_f64)
        .or_else(|| status.get("total_act_energy").and_then(Value::as_f64));
    if let Some(total) = total {
        values.push(ObservedCapability {
            name: Some("Energy".into()),
            kind: CapabilityKind::Energy,
            value: CapabilityValue::Number(total),
            unit: Some("Wh".into()),
            writable: false,
            options: Vec::new(),
        });
    }
    values
}
