use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::{ObservedCapability, shelly::ComponentBatch},
};
use serde_json::Value;

pub(super) fn batch(
    configured_id: &str,
    component: &str,
    name: String,
    observations: Vec<ObservedCapability>,
) -> ComponentBatch {
    ComponentBatch {
        address: super::super::super::address(configured_id, component),
        name,
        observations,
    }
}

pub(super) fn title(value: &str) -> String {
    let mut characters = value.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + characters.as_str()
    })
}

pub(super) fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: Vec::new(),
    }
}

pub(super) fn number(
    status: &Value,
    field: &str,
    name: &str,
    kind: CapabilityKind,
    unit: Option<&str>,
) -> Option<ObservedCapability> {
    Some(observed(
        name,
        kind,
        CapabilityValue::Number(status.get(field)?.as_f64()?),
        unit,
        false,
    ))
}

pub(super) fn writable_number(
    status: &Value,
    field: &str,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Option<ObservedCapability> {
    Some(observed(
        name,
        kind,
        CapabilityValue::Number(status.get(field)?.as_f64()?),
        Some(unit),
        true,
    ))
}

pub(super) fn nested_number(
    status: &Value,
    pointer: &str,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Option<ObservedCapability> {
    Some(observed(
        name,
        kind,
        CapabilityValue::Number(status.pointer(pointer)?.as_f64()?),
        Some(unit),
        false,
    ))
}

pub(super) fn boolean(
    status: &Value,
    field: &str,
    name: &str,
    kind: CapabilityKind,
    writable: bool,
) -> Option<ObservedCapability> {
    Some(observed(
        name,
        kind,
        CapabilityValue::Boolean(status.get(field)?.as_bool()?),
        None,
        writable,
    ))
}

pub(super) fn boolean_or_number(
    status: &Value,
    field: &str,
    name: &str,
    kind: CapabilityKind,
) -> Option<ObservedCapability> {
    let value = status.get(field)?;
    let value = value
        .as_bool()
        .or_else(|| value.as_f64().map(|value| value != 0.0))?;
    Some(observed(
        name,
        kind,
        CapabilityValue::Boolean(value),
        None,
        false,
    ))
}

pub(super) fn nested_boolean(
    status: &Value,
    pointer: &str,
    name: &str,
    kind: CapabilityKind,
) -> Option<ObservedCapability> {
    Some(observed(
        name,
        kind,
        CapabilityValue::Boolean(status.pointer(pointer)?.as_bool()?),
        None,
        false,
    ))
}
