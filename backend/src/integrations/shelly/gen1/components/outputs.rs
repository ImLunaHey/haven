use super::helpers::{batch, boolean, boolean_or_number, number, observed, title, writable_number};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::{ObservedCapability, shelly::ComponentBatch},
};
use serde_json::Value;

pub(super) fn map(
    configured_id: &str,
    device_name: &str,
    status: &Value,
    settings: &Value,
) -> Vec<ComponentBatch> {
    let mut batches = Vec::new();
    let meters = status.get("meters").and_then(Value::as_array);
    map_array(
        status,
        settings,
        "relays",
        "relay",
        device_name,
        configured_id,
        &mut batches,
        |value, index| relay(value, meters.and_then(|meters| meters.get(index))),
    );
    map_array(
        status,
        settings,
        "lights",
        "light",
        device_name,
        configured_id,
        &mut batches,
        |value, index| light(value, meters.and_then(|meters| meters.get(index))),
    );
    map_array(
        status,
        settings,
        "rollers",
        "roller",
        device_name,
        configured_id,
        &mut batches,
        |value, index| roller(value, meters.and_then(|meters| meters.get(index))),
    );
    map_array(
        status,
        settings,
        "inputs",
        "input",
        device_name,
        configured_id,
        &mut batches,
        |value, _| input(value),
    );
    map_array(
        status,
        settings,
        "emeters",
        "emeter",
        device_name,
        configured_id,
        &mut batches,
        |value, _| emeter(value),
    );
    batches
}

#[allow(clippy::too_many_arguments)]
fn map_array(
    status: &Value,
    settings: &Value,
    field: &str,
    component: &str,
    device_name: &str,
    configured_id: &str,
    batches: &mut Vec<ComponentBatch>,
    observations: impl Fn(&Value, usize) -> Vec<ObservedCapability>,
) {
    let Some(items) = status.get(field).and_then(Value::as_array) else {
        return;
    };
    for (index, item) in items.iter().enumerate() {
        let observations = observations(item, index);
        if observations.is_empty() {
            continue;
        }
        let label = settings
            .get(field)
            .and_then(Value::as_array)
            .and_then(|items| items.get(index))
            .and_then(|item| item.get("name"))
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{} {}", title(component), index + 1));
        let component = format!("{component}:{index}");
        batches.push(batch(
            configured_id,
            &component,
            format!("{device_name} · {label}"),
            observations,
        ));
    }
}

fn relay(status: &Value, meter: Option<&Value>) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(boolean(
        status,
        "ison",
        "Power",
        CapabilityKind::Switch,
        true,
    ));
    values.extend(boolean_or_number(
        status,
        "overpower",
        "Overpower",
        CapabilityKind::Problem,
    ));
    if let Some(meter) = meter {
        add_meter(meter, true, &mut values);
    }
    values
}

fn light(status: &Value, meter: Option<&Value>) -> Vec<ObservedCapability> {
    let mut values = relay(status, meter);
    values.extend(writable_number(
        status,
        "brightness",
        "Brightness",
        CapabilityKind::Brightness,
        "%",
    ));
    values.extend(writable_number(
        status,
        "temp",
        "Colour temperature",
        CapabilityKind::ColorTemperature,
        "K",
    ));
    values
}

fn roller(status: &Value, meter: Option<&Value>) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(writable_number(
        status,
        "current_pos",
        "Position",
        CapabilityKind::CoverPosition,
        "%",
    ));
    if let Some(state) = status.get("state").and_then(Value::as_str) {
        let state = if state == "stop" { "stopped" } else { state };
        values.push(observed(
            "State",
            CapabilityKind::CoverState,
            CapabilityValue::Text(state.into()),
            None,
            true,
        ));
    }
    values.extend(boolean(
        status,
        "safety_switch",
        "Safety switch",
        CapabilityKind::Safety,
        false,
    ));
    values.extend(boolean(
        status,
        "overtemperature",
        "Overtemperature",
        CapabilityKind::Heat,
        false,
    ));
    if let Some(meter) = meter {
        add_meter(meter, true, &mut values);
    }
    values
}

fn input(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(boolean_or_number(
        status,
        "input",
        "Input",
        CapabilityKind::GenericBoolean,
    ));
    if let Some(event) = status
        .get("event")
        .and_then(Value::as_str)
        .filter(|event| !event.is_empty())
    {
        values.push(observed(
            "Button event",
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text(event.into()),
            None,
            false,
        ));
    }
    values.extend(number(
        status,
        "event_cnt",
        "Event counter",
        CapabilityKind::Count,
        None,
    ));
    values
}

fn emeter(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    for (field, name, kind, unit) in [
        ("voltage", "Voltage", CapabilityKind::Voltage, "V"),
        ("current", "Current", CapabilityKind::Current, "A"),
        ("power", "Power", CapabilityKind::Power, "W"),
        (
            "reactive",
            "Reactive power",
            CapabilityKind::ReactivePower,
            "var",
        ),
        ("pf", "Power factor", CapabilityKind::PowerFactor, ""),
        ("total", "Energy", CapabilityKind::Energy, "Wh"),
        (
            "total_returned",
            "Returned energy",
            CapabilityKind::Energy,
            "Wh",
        ),
    ] {
        values.extend(number(
            status,
            field,
            name,
            kind,
            (!unit.is_empty()).then_some(unit),
        ));
    }
    values
}

fn add_meter(status: &Value, watt_minutes: bool, values: &mut Vec<ObservedCapability>) {
    values.extend(number(
        status,
        "power",
        "Power",
        CapabilityKind::Power,
        Some("W"),
    ));
    if let Some(total) = status.get("total").and_then(Value::as_f64) {
        let watt_hours = if watt_minutes { total / 60.0 } else { total };
        values.push(observed(
            "Energy",
            CapabilityKind::Energy,
            CapabilityValue::Number(watt_hours),
            Some("Wh"),
            false,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_outputs_events_and_energy() {
        let status = serde_json::json!({
            "relays": [{"ison": true, "overpower": false}],
            "meters": [{"power": 60.0, "total": 120.0}],
            "inputs": [{"input": 1, "event": "S", "event_cnt": 4}],
            "lights": [{"ison": true, "brightness": 45, "temp": 3200}],
            "rollers": [{"state": "stop", "current_pos": 73}],
            "emeters": [{"voltage": 231.0, "power": 500.0, "reactive": 12.0, "pf": 0.98, "total": 12000.0}]
        });
        let settings = serde_json::json!({"relays": [{"name": "Coffee machine"}]});
        let batches = map("kitchen", "Kitchen Shelly", &status, &settings);
        let relay = batches
            .iter()
            .find(|batch| batch.address.ends_with("relay:0"))
            .expect("relay");
        assert_eq!(relay.name, "Kitchen Shelly · Coffee machine");
        assert!(relay.observations.iter().any(|value| {
            value.kind == CapabilityKind::Energy && value.value == CapabilityValue::Number(2.0)
        }));
        assert!(
            batches
                .iter()
                .find(|batch| batch.address.ends_with("input:0"))
                .expect("input")
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::ButtonEvent)
        );
        assert!(
            batches
                .iter()
                .find(|batch| batch.address.ends_with("roller:0"))
                .expect("roller")
                .observations
                .iter()
                .any(|value| {
                    value.kind == CapabilityKind::CoverState
                        && value.value == CapabilityValue::Text("stopped".into())
                })
        );
        assert!(
            batches
                .iter()
                .find(|batch| batch.address.ends_with("emeter:0"))
                .expect("meter")
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::ReactivePower)
        );
    }
}
