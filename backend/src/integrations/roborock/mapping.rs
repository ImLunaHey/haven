use std::collections::HashMap;

use serde_json::Value;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::RoborockError;

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub name: String,
    pub model: String,
    pub category: String,
    pub local_key: String,
    pub protocol: Option<String>,
    pub firmware: Option<String>,
    pub online: bool,
    pub observations: Vec<ObservedCapability>,
}

pub fn device_address(id: &str) -> String {
    format!("roborock:{id}")
}
pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    device.observations.clone()
}

pub(super) fn home(value: &Value) -> Result<Vec<DeviceSnapshot>, RoborockError> {
    let products = value
        .get("products")
        .and_then(Value::as_array)
        .ok_or_else(|| RoborockError::InvalidResponse("missing products".into()))?;
    let products = products
        .iter()
        .filter_map(|product| {
            Some((
                product.get("id")?.as_str()?.to_owned(),
                (
                    text(product.get("model"))?,
                    text(product.get("category")).unwrap_or_else(|| "unknown".into()),
                ),
            ))
        })
        .collect::<HashMap<_, _>>();
    let mut devices = Vec::new();
    for item in ["devices", "receivedDevices", "received_devices"] {
        for device in value
            .get(item)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if devices.len() >= 256 {
                return Err(RoborockError::InvalidResponse("too many devices".into()));
            }
            let Some(id) = text(device.get("duid")) else {
                continue;
            };
            let product_id = text(device.get("productId").or_else(|| device.get("product_id")))
                .unwrap_or_default();
            let (model, category) = products
                .get(&product_id)
                .cloned()
                .unwrap_or_else(|| ("Roborock device".into(), "unknown".into()));
            let online = device
                .get("online")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let status = device
                .get("deviceStatus")
                .or_else(|| device.get("device_status"));
            let protocol = text(device.get("pv"));
            let mut observations = status_observations(status, online);
            if protocol.as_deref() != Some("1.0") {
                observations.retain(|item| item.kind != CapabilityKind::VacuumCommand);
            }
            devices.push(DeviceSnapshot {
                id,
                name: text(device.get("name")).unwrap_or_else(|| "Roborock".into()),
                model,
                category,
                local_key: text(device.get("localKey").or_else(|| device.get("local_key")))
                    .unwrap_or_default(),
                protocol,
                firmware: text(device.get("fv")),
                online,
                observations,
            });
        }
    }
    devices.sort_by(|left, right| left.id.cmp(&right.id));
    devices.dedup_by(|left, right| left.id == right.id);
    Ok(devices)
}

fn status_observations(status: Option<&Value>, online: bool) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Connectivity",
        CapabilityKind::Connectivity,
        online,
        false,
    )];
    let status = status.unwrap_or(&Value::Null);
    if let Some(battery) = number_value(status, &["battery", "122"]) {
        output.push(number(
            "Battery",
            CapabilityKind::Battery,
            battery,
            Some("%"),
            false,
        ));
    }
    if let Some(state) = text_or_number(status, &["state", "121"]) {
        output.push(text_value(
            "State",
            CapabilityKind::VacuumState,
            &state,
            false,
            vec![],
        ));
    }
    if let Some(error) = number_value(status, &["error_code", "errorCode", "120"]) {
        output.push(boolean(
            "Problem",
            CapabilityKind::Problem,
            error != 0.0,
            false,
        ));
    }
    if let Some(seconds) = number_value(status, &["clean_time", "cleanTime"]) {
        output.push(number(
            "Current clean time",
            CapabilityKind::Duration,
            seconds,
            Some("s"),
            false,
        ));
    }
    if let Some(area) = number_value(status, &["clean_area", "cleanArea"]) {
        output.push(number(
            "Current clean area",
            CapabilityKind::Area,
            area / 1_000_000.0,
            Some("m²"),
            false,
        ));
    }
    output.push(text_value(
        "Vacuum command",
        CapabilityKind::VacuumCommand,
        "idle",
        true,
        vec![
            "start".into(),
            "pause".into(),
            "stop".into(),
            "dock".into(),
            "locate".into(),
        ],
    ));
    output
}

pub fn apply_status(device: &mut DeviceSnapshot, status: &Value) {
    device.online = true;
    device.observations = status_observations(Some(status), true);
}

pub fn command_method(value: &CapabilityValue) -> Option<&'static str> {
    match value {
        CapabilityValue::Text(value) => match value.as_str() {
            "start" => Some("app_start"),
            "pause" => Some("app_pause"),
            "stop" => Some("app_stop"),
            "dock" => Some("app_charge"),
            "locate" => Some("find_me"),
            _ => None,
        },
        _ => None,
    }
}
fn number_value(value: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| {
        value
            .get(key)
            .and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
    })
}
fn text_or_number(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value.get(key))
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_i64().map(|value| value.to_string()))
        })
}
fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 4096)
        .map(str::to_owned)
}
fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}
fn number(
    name: &str,
    kind: CapabilityKind,
    value: f64,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    }
}
fn text_value(
    name: &str,
    kind: CapabilityKind,
    value: &str,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn maps_account_inventory_without_exposing_local_keys() {
        let value = json!({"products":[{"id":"p1","model":"roborock.vacuum.a27","category":"robot.vacuum.cleaner"}],"devices":[{"duid":"abc","name":"Luna","localKey":"private","productId":"p1","online":true,"pv":"1.0","deviceStatus":{"battery":72,"state":8,"cleanArea":2000000}}]});
        let devices = home(&value).unwrap();
        assert_eq!(devices[0].model, "roborock.vacuum.a27");
        assert_eq!(devices[0].protocol.as_deref(), Some("1.0"));
        assert!(
            devices[0]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Battery)
        );
        assert_eq!(
            command_method(&CapabilityValue::Text("dock".into())),
            Some("app_charge")
        );
    }

    #[test]
    fn live_status_replaces_stale_inventory_status() {
        let mut device = DeviceSnapshot {
            id: "abc".into(),
            name: "Luna".into(),
            model: "roborock.vacuum.a27".into(),
            category: "robot.vacuum.cleaner".into(),
            local_key: "private".into(),
            protocol: Some("1.0".into()),
            firmware: None,
            online: false,
            observations: vec![],
        };
        apply_status(&mut device, &json!({"battery": 88, "state": 8}));
        assert!(device.online);
        assert!(device.observations.iter().any(|item| {
            item.kind == CapabilityKind::Battery && item.value == CapabilityValue::Number(88.0)
        }));
    }
}
