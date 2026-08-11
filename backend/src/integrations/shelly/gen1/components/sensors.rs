use super::helpers::{
    batch, boolean, boolean_or_number, nested_boolean, nested_number, number, observed,
};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::{ObservedCapability, shelly::ComponentBatch},
};
use serde_json::Value;

pub(super) fn map(configured_id: &str, device_name: &str, status: &Value) -> Vec<ComponentBatch> {
    let mut batches = Vec::new();
    let environment = environment(status);
    if !environment.is_empty() {
        batches.push(batch(
            configured_id,
            "environment:0",
            format!("{device_name} · Environment"),
            environment,
        ));
    }
    batches.extend(external(
        configured_id,
        device_name,
        status,
        "ext_temperature",
        "temperature",
        "Temperature",
        CapabilityKind::Temperature,
        "°C",
    ));
    batches.extend(external(
        configured_id,
        device_name,
        status,
        "ext_humidity",
        "humidity",
        "Humidity",
        CapabilityKind::Humidity,
        "%",
    ));
    let system = system(status);
    if !system.is_empty() {
        batches.push(batch(
            configured_id,
            "system:0",
            format!("{device_name} · Device health"),
            system,
        ));
    }
    batches
}

fn environment(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(nested_number(
        status,
        "/tmp/tC",
        "Temperature",
        CapabilityKind::Temperature,
        "°C",
    ));
    values.extend(nested_number(
        status,
        "/hum/value",
        "Humidity",
        CapabilityKind::Humidity,
        "%",
    ));
    values.extend(nested_number(
        status,
        "/lux/value",
        "Illuminance",
        CapabilityKind::Illuminance,
        "lx",
    ));
    values.extend(nested_number(
        status,
        "/bat/value",
        "Battery",
        CapabilityKind::Battery,
        "%",
    ));
    values.extend(nested_number(
        status,
        "/bat/voltage",
        "Battery voltage",
        CapabilityKind::Voltage,
        "V",
    ));
    values.extend(boolean_or_number(
        status,
        "flood",
        "Flood",
        CapabilityKind::MoistureDetected,
    ));
    values.extend(boolean_or_number(
        status,
        "smoke",
        "Smoke",
        CapabilityKind::Smoke,
    ));
    values.extend(boolean_or_number(
        status,
        "charger",
        "Charging",
        CapabilityKind::BatteryCharging,
    ));
    values
}

fn system(status: &Value) -> Vec<ObservedCapability> {
    let mut values = Vec::new();
    values.extend(number(
        status,
        "uptime",
        "Uptime",
        CapabilityKind::Uptime,
        Some("s"),
    ));
    values.extend(number(
        status,
        "ram_free",
        "Free memory",
        CapabilityKind::MemoryUsage,
        Some("B"),
    ));
    values.extend(nested_number(
        status,
        "/wifi_sta/rssi",
        "Signal",
        CapabilityKind::SignalStrength,
        "dBm",
    ));
    values.extend(nested_boolean(
        status,
        "/wifi_sta/connected",
        "Wi-Fi",
        CapabilityKind::Connectivity,
    ));
    values.extend(nested_boolean(
        status,
        "/update/has_update",
        "Update available",
        CapabilityKind::UpdateAvailable,
    ));
    values.extend(boolean(
        status,
        "overtemperature",
        "Overtemperature",
        CapabilityKind::Heat,
        false,
    ));
    values
}

#[allow(clippy::too_many_arguments)]
fn external(
    configured_id: &str,
    device_name: &str,
    status: &Value,
    field: &str,
    component: &str,
    label: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Vec<ComponentBatch> {
    let Some(values) = status.get(field).and_then(Value::as_object) else {
        return Vec::new();
    };
    values
        .iter()
        .filter_map(|(id, value)| {
            let value = value
                .get("tC")
                .or_else(|| value.get("hum"))
                .and_then(Value::as_f64)?;
            let component = format!("{component}:{id}");
            Some(batch(
                configured_id,
                &component,
                format!("{device_name} · {label} {id}"),
                vec![observed(
                    label,
                    kind.clone(),
                    CapabilityValue::Number(value),
                    Some(unit),
                    false,
                )],
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_environment_external_sensors_and_health() {
        let status = serde_json::json!({
            "tmp": {"tC": 22.5}, "hum": {"value": 46.0}, "bat": {"value": 81.0},
            "ext_temperature": {"0": {"tC": 18.5}},
            "ext_humidity": {"0": {"hum": 61.0}},
            "wifi_sta": {"connected": true, "rssi": -54}, "uptime": 7200
        });
        let batches = map("kitchen", "Kitchen Shelly", &status);
        assert!(
            batches
                .iter()
                .find(|batch| batch.address.ends_with("environment:0"))
                .expect("environment")
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::Temperature)
        );
        assert!(
            batches
                .iter()
                .any(|batch| batch.address.ends_with("temperature:0"))
        );
        assert!(
            batches
                .iter()
                .any(|batch| batch.address.ends_with("humidity:0"))
        );
        assert!(
            batches
                .iter()
                .find(|batch| batch.address.ends_with("system:0"))
                .expect("system")
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::Connectivity)
        );
    }
}
