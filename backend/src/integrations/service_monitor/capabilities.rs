use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) fn push_text(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    pointers: &[&str],
    kind: CapabilityKind,
) {
    if let Some(text_value) = pointers
        .iter()
        .find_map(|pointer| value.pointer(pointer))
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_u64().map(|value| value.to_string()))
        })
    {
        output.push(text(kind, text_value));
    }
}

pub(super) fn push_number(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    pointers: &[&str],
    kind: CapabilityKind,
    unit: Option<&str>,
) {
    if let Some(number_value) = pointers
        .iter()
        .find_map(|pointer| value.pointer(pointer))
        .and_then(json_number)
    {
        output.push(number(kind, number_value, unit));
    }
}

pub(super) fn json_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.replace(',', "").parse().ok())
        .filter(|value| value.is_finite())
}

pub(super) fn first_object_number(value: Option<&Value>) -> Option<f64> {
    value?.as_object()?.values().find_map(json_number)
}

pub(super) fn boolean(kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

pub(super) fn number(kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable: false,
        options: Vec::new(),
    }
}

pub(super) fn text(kind: CapabilityKind, value: String) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Text(value),
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_finite_json_numbers_and_rejects_non_finite_values() {
        assert_eq!(json_number(&serde_json::json!("1,234.5")), Some(1234.5));
        assert_eq!(json_number(&serde_json::json!(42)), Some(42.0));
        assert_eq!(json_number(&serde_json::json!("not-a-number")), None);
    }

    #[test]
    fn pointer_helpers_add_only_present_values() {
        let value = serde_json::json!({"temperature": 21.5, "status": "online"});
        let mut output = Vec::new();
        push_number(
            &mut output,
            &value,
            &["/temperature"],
            CapabilityKind::Temperature,
            Some("°C"),
        );
        push_text(
            &mut output,
            &value,
            &["/missing", "/status"],
            CapabilityKind::Text,
        );
        assert_eq!(output.len(), 2);
    }
}
