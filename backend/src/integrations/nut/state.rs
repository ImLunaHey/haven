use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use std::collections::{HashMap, HashSet};

pub(super) fn observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    let status = variables
        .get("ups.status")
        .map(|value| value.split_whitespace().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut values = status_observations(&status);
    values.extend(
        [
            number(variables, "battery.charge", CapabilityKind::Battery, "%"),
            number(variables, "battery.runtime", CapabilityKind::Duration, "s"),
            number(variables, "battery.voltage", CapabilityKind::Voltage, "V"),
            number(variables, "battery.current", CapabilityKind::Current, "A"),
            number(variables, "ups.load", CapabilityKind::LoadPercentage, "%"),
            number(variables, "ups.realpower", CapabilityKind::Power, "W"),
            number(variables, "ups.power", CapabilityKind::ApparentPower, "VA"),
            number(variables, "input.voltage", CapabilityKind::Voltage, "V"),
            number(
                variables,
                "input.frequency",
                CapabilityKind::Frequency,
                "Hz",
            ),
            number(
                variables,
                "ups.temperature",
                CapabilityKind::Temperature,
                "°C",
            ),
        ]
        .into_iter()
        .flatten(),
    );
    let mut seen = HashSet::new();
    values.retain(|observation| {
        let key = serde_json::to_string(&observation.kind).unwrap_or_default();
        seen.insert(key)
    });
    values
}

fn status_observations(status: &[&str]) -> Vec<ObservedCapability> {
    let status_text = status
        .iter()
        .map(|value| status_label(value))
        .collect::<Vec<_>>()
        .join(", ");
    let mut values = Vec::new();
    if !status_text.is_empty() {
        values.push(observation(
            CapabilityKind::Enumeration,
            CapabilityValue::Text(status_text),
            None,
        ));
    }
    values.extend([
        observation(
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
            None,
        ),
        observation(
            CapabilityKind::BatteryLow,
            CapabilityValue::Boolean(status.contains(&"LB")),
            None,
        ),
        observation(
            CapabilityKind::BatteryCharging,
            CapabilityValue::Boolean(status.contains(&"CHRG")),
            None,
        ),
        observation(
            CapabilityKind::PowerDetected,
            CapabilityValue::Boolean(status.contains(&"OL")),
            None,
        ),
        observation(
            CapabilityKind::Problem,
            CapabilityValue::Boolean(
                status
                    .iter()
                    .any(|value| matches!(*value, "RB" | "OVER" | "FSD" | "ALARM")),
            ),
            None,
        ),
    ]);
    values
}

fn status_label(value: &str) -> &str {
    match value {
        "OL" => "online",
        "OB" => "on battery",
        "LB" => "low battery",
        "RB" => "replace battery",
        "CHRG" => "charging",
        "DISCHRG" => "discharging",
        "BYPASS" => "bypass",
        "OFF" => "offline",
        "OVER" => "overloaded",
        "FSD" => "forced shutdown",
        "ALARM" => "alarm",
        other => other,
    }
}

fn number(
    variables: &HashMap<String, String>,
    key: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Option<ObservedCapability> {
    let value = variables.get(key)?.parse::<f64>().ok()?;
    value
        .is_finite()
        .then(|| observation(kind, CapabilityValue::Number(value), Some(unit)))
}

fn observation(
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable: false,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_core_ups_values_to_typed_capabilities() {
        let variables = HashMap::from([
            ("ups.status".into(), "OB LB DISCHRG".into()),
            ("battery.charge".into(), "18".into()),
            ("battery.runtime".into(), "420".into()),
            ("ups.realpower".into(), "310".into()),
        ]);
        let values = observations(&variables);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Battery
                    && value.value == CapabilityValue::Number(18.0))
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::BatteryLow
                    && value.value == CapabilityValue::Boolean(true))
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Problem
                    && value.value == CapabilityValue::Boolean(false))
        );
    }
}
