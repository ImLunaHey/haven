use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use std::collections::HashMap;

pub(super) fn observations(
    variables: &HashMap<String, String>,
    commands: Vec<String>,
) -> Vec<ObservedCapability> {
    let status = variables
        .get("ups.status")
        .map(|value| value.split_whitespace().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut values = status_observations(&status);
    values.extend(battery_observations(variables));
    values.extend(power_observations(variables));
    values.extend(input_output_observations(variables));
    values.extend(environment_observations(variables));
    if !commands.is_empty() {
        values.push(ObservedCapability {
            name: Some("UPS operations".into()),
            kind: CapabilityKind::UpsCommand,
            value: CapabilityValue::Text("ready".into()),
            unit: None,
            writable: true,
            options: commands,
        });
    }
    values
}

fn battery_observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    numbers(
        variables,
        &[
            ("battery.charge", CapabilityKind::Battery, "%"),
            ("battery.charge.low", CapabilityKind::Battery, "%"),
            ("battery.runtime", CapabilityKind::Duration, "s"),
            ("battery.runtime.low", CapabilityKind::Duration, "s"),
            ("battery.voltage", CapabilityKind::Voltage, "V"),
            ("battery.voltage.nominal", CapabilityKind::Voltage, "V"),
            ("battery.current", CapabilityKind::Current, "A"),
        ],
    )
}

fn power_observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    numbers(
        variables,
        &[
            ("ups.load", CapabilityKind::LoadPercentage, "%"),
            ("ups.load.high", CapabilityKind::LoadPercentage, "%"),
            ("ups.realpower", CapabilityKind::Power, "W"),
            ("ups.realpower.nominal", CapabilityKind::Power, "W"),
            ("ups.power", CapabilityKind::ApparentPower, "VA"),
            ("ups.power.nominal", CapabilityKind::ApparentPower, "VA"),
        ],
    )
}

fn input_output_observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    numbers(
        variables,
        &[
            ("input.voltage", CapabilityKind::Voltage, "V"),
            ("input.voltage.minimum", CapabilityKind::Voltage, "V"),
            ("input.voltage.maximum", CapabilityKind::Voltage, "V"),
            ("input.voltage.nominal", CapabilityKind::Voltage, "V"),
            ("input.frequency", CapabilityKind::Frequency, "Hz"),
            ("input.frequency.nominal", CapabilityKind::Frequency, "Hz"),
            ("output.voltage", CapabilityKind::Voltage, "V"),
            ("output.voltage.nominal", CapabilityKind::Voltage, "V"),
            ("output.frequency", CapabilityKind::Frequency, "Hz"),
            ("output.frequency.nominal", CapabilityKind::Frequency, "Hz"),
        ],
    )
}

fn environment_observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    numbers(
        variables,
        &[
            ("ups.temperature", CapabilityKind::Temperature, "°C"),
            ("battery.temperature", CapabilityKind::Temperature, "°C"),
            ("ambient.temperature", CapabilityKind::Temperature, "°C"),
            ("ambient.humidity", CapabilityKind::Humidity, "%"),
        ],
    )
}

fn numbers(
    variables: &HashMap<String, String>,
    specs: &[(&str, CapabilityKind, &str)],
) -> Vec<ObservedCapability> {
    specs
        .iter()
        .filter_map(|(key, kind, unit)| number(variables, key, kind.clone(), unit))
        .collect()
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
    value.is_finite().then(|| {
        let mut observation = observation(kind, CapabilityValue::Number(value), Some(unit));
        observation.name = Some(variable_name(key));
        observation
    })
}

fn variable_name(key: &str) -> String {
    key.split('.')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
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
            ("input.voltage".into(), "231.2".into()),
            ("battery.voltage".into(), "27.1".into()),
        ]);
        let values = observations(&variables, vec!["test.battery.start.quick".into()]);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Battery
                    && value.value == CapabilityValue::Number(18.0))
        );
        let voltages = values
            .iter()
            .filter(|value| value.kind == CapabilityKind::Voltage)
            .collect::<Vec<_>>();
        assert_eq!(voltages.len(), 2);
        assert!(
            voltages
                .iter()
                .any(|value| value.name.as_deref() == Some("Input Voltage"))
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
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::UpsCommand && value.writable)
        );
    }
}
