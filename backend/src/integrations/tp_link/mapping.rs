use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::{
    config::TpLinkDeviceConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::transport::TpLinkError;

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub name: String,
    pub manufacturer: String,
    pub model: Option<String>,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TpLinkCandidate {
    pub id: String,
    pub name: String,
    pub host: String,
    pub model: Option<String>,
    pub protocol: String,
}

pub fn device_address(id: &str) -> String {
    format!("tp_link:{id}")
}

pub fn observations(snapshot: &DeviceSnapshot) -> Vec<ObservedCapability> {
    snapshot.observations.clone()
}

pub fn legacy_candidate(host: &str, response: &Value) -> Option<TpLinkCandidate> {
    let info = response.pointer("/system/get_sysinfo")?;
    if info
        .get("err_code")
        .and_then(Value::as_i64)
        .unwrap_or_default()
        != 0
    {
        return None;
    }
    let model = info
        .get("model")
        .or_else(|| info.get("type"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 100)
        .map(str::to_owned);
    let raw_id = ["deviceId", "device_id", "mac", "mic_mac"]
        .into_iter()
        .find_map(|key| info.get(key).and_then(Value::as_str))
        .or_else(|| model.as_deref())?;
    let id = normalize_id(raw_id)?;
    let name = info
        .get("alias")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 100)
        .map(str::to_owned)
        .or_else(|| model.clone())
        .unwrap_or_else(|| "TP-Link device".into());
    Some(TpLinkCandidate {
        id,
        name,
        host: host.into(),
        model,
        protocol: "legacy".into(),
    })
}

fn normalize_id(value: &str) -> Option<String> {
    let id = value
        .chars()
        .filter_map(|character| {
            character
                .is_ascii_alphanumeric()
                .then(|| character.to_ascii_lowercase())
                .or_else(|| matches!(character, '-' | '_').then_some('-'))
        })
        .take(80)
        .collect::<String>();
    (!id.is_empty()).then_some(id)
}

pub(super) fn legacy_snapshot(
    config: &TpLinkDeviceConfig,
    response: &Value,
) -> Result<DeviceSnapshot, TpLinkError> {
    let info = response
        .pointer("/system/get_sysinfo")
        .ok_or_else(|| TpLinkError::InvalidResponse("missing legacy system info".into()))?;
    if info
        .get("err_code")
        .and_then(Value::as_i64)
        .unwrap_or_default()
        != 0
    {
        return Err(TpLinkError::InvalidResponse(
            "legacy system info returned an error".into(),
        ));
    }
    let energy = response.pointer("/emeter/get_realtime");
    Ok(snapshot_from_info(config, info, energy, true))
}

pub(super) fn smart_snapshot(
    config: &TpLinkDeviceConfig,
    info: &Value,
    energy: Option<&Value>,
) -> Result<DeviceSnapshot, TpLinkError> {
    if !info.is_object() {
        return Err(TpLinkError::InvalidResponse(
            "missing smart device info".into(),
        ));
    }
    Ok(snapshot_from_info(config, info, energy, false))
}

fn snapshot_from_info(
    config: &TpLinkDeviceConfig,
    info: &Value,
    energy: Option<&Value>,
    legacy: bool,
) -> DeviceSnapshot {
    let mut output = vec![boolean(
        "Local connectivity",
        CapabilityKind::Connectivity,
        true,
        false,
    )];
    let light = info.get("light_state").unwrap_or(info);
    let on = if legacy {
        light
            .get("on_off")
            .or_else(|| info.get("relay_state"))
            .and_then(value_bool)
    } else {
        info.get("device_on").and_then(value_bool)
    };
    if let Some(on) = on {
        output.push(boolean("Switch", CapabilityKind::Switch, on, true));
    }
    add_number(
        &mut output,
        light,
        "brightness",
        "Brightness",
        CapabilityKind::Brightness,
        Some("%"),
        true,
        1.0,
    );
    add_number(
        &mut output,
        light,
        "hue",
        "Hue",
        CapabilityKind::ColorHue,
        Some("°"),
        true,
        1.0,
    );
    add_number(
        &mut output,
        light,
        "saturation",
        "Saturation",
        CapabilityKind::ColorSaturation,
        Some("%"),
        true,
        1.0,
    );
    add_number(
        &mut output,
        light,
        "color_temp",
        "Color temperature",
        CapabilityKind::ColorTemperature,
        Some("K"),
        true,
        1.0,
    );
    add_number(
        &mut output,
        info,
        "rssi",
        "Signal strength",
        CapabilityKind::SignalStrength,
        Some("dBm"),
        false,
        1.0,
    );
    add_number(
        &mut output,
        info,
        "on_time",
        "On time",
        CapabilityKind::Duration,
        Some("s"),
        false,
        1.0,
    );
    if let Some(overheated) = info.get("overheated").and_then(value_bool) {
        output.push(boolean(
            "Overheated",
            CapabilityKind::Problem,
            overheated,
            false,
        ));
    }
    if let Some(energy) = energy {
        let energy = energy.get("result").unwrap_or(energy);
        add_first_number(
            &mut output,
            energy,
            &["current_power", "power", "power_mw"],
            "Power",
            CapabilityKind::Power,
            Some("W"),
            &[1.0, 1.0, 1_000.0],
        );
        add_first_number(
            &mut output,
            energy,
            &["today_energy", "total", "total_wh"],
            "Energy",
            CapabilityKind::Energy,
            Some("kWh"),
            &[1_000.0, 1.0, 1_000.0],
        );
        add_first_number(
            &mut output,
            energy,
            &["current", "current_ma"],
            "Current",
            CapabilityKind::Current,
            Some("A"),
            &[1.0, 1_000.0],
        );
        add_first_number(
            &mut output,
            energy,
            &["voltage", "voltage_mv"],
            "Voltage",
            CapabilityKind::Voltage,
            Some("V"),
            &[1.0, 1_000.0],
        );
    }
    let reported_name = if legacy {
        info.get("alias").and_then(Value::as_str).map(str::to_owned)
    } else {
        info.get("nickname")
            .and_then(Value::as_str)
            .and_then(|value| STANDARD.decode(value).ok())
            .and_then(|value| String::from_utf8(value).ok())
    };
    DeviceSnapshot {
        name: reported_name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| config.name.clone()),
        manufacturer: if legacy {
            "TP-Link Kasa"
        } else {
            "TP-Link Tapo/Kasa"
        }
        .into(),
        model: info
            .get("model")
            .or_else(|| info.get("type"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        observations: output,
    }
}

pub fn command_payload(
    config: &TpLinkDeviceConfig,
    kind: &CapabilityKind,
    _capability_name: &str,
    value: &CapabilityValue,
) -> Option<Value> {
    if config.protocol == "legacy" {
        legacy_command(kind, value)
    } else {
        smart_command(kind, value)
    }
}

fn legacy_command(kind: &CapabilityKind, value: &CapabilityValue) -> Option<Value> {
    match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(value)) => {
            Some(json!({"system":{"set_relay_state":{"state":u8::from(*value)}}}))
        }
        (CapabilityKind::Brightness, CapabilityValue::Number(value)) => {
            transition("brightness", value.clamp(0.0, 100.0))
        }
        (CapabilityKind::ColorHue, CapabilityValue::Number(value)) => {
            transition("hue", value.clamp(0.0, 360.0))
        }
        (CapabilityKind::ColorSaturation, CapabilityValue::Number(value)) => {
            transition("saturation", value.clamp(0.0, 100.0))
        }
        (CapabilityKind::ColorTemperature, CapabilityValue::Number(value)) => {
            transition("color_temp", value.clamp(1_500.0, 9_000.0))
        }
        _ => None,
    }
}

fn transition(key: &str, value: f64) -> Option<Value> {
    let mut state = serde_json::Map::new();
    state.insert(key.into(), json!(value.round() as i64));
    Some(json!({"smartlife.iot.smartbulb.lightingservice":{"transition_light_state":state}}))
}

fn smart_command(kind: &CapabilityKind, value: &CapabilityValue) -> Option<Value> {
    let params = match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(value)) => json!({"device_on":value}),
        (CapabilityKind::Brightness, CapabilityValue::Number(value)) => {
            json!({"brightness":value.clamp(0.0, 100.0).round() as i64})
        }
        (CapabilityKind::ColorHue, CapabilityValue::Number(value)) => {
            json!({"hue":value.clamp(0.0, 360.0).round() as i64})
        }
        (CapabilityKind::ColorSaturation, CapabilityValue::Number(value)) => {
            json!({"saturation":value.clamp(0.0, 100.0).round() as i64})
        }
        (CapabilityKind::ColorTemperature, CapabilityValue::Number(value)) => {
            json!({"color_temp":value.clamp(1_500.0, 9_000.0).round() as i64})
        }
        (CapabilityKind::FanPercentage, CapabilityValue::Number(value)) => {
            json!({"fan_speed_level":value.clamp(0.0, 100.0).round() as i64})
        }
        _ => return None,
    };
    Some(json!({"params":params}))
}

fn add_number(
    output: &mut Vec<ObservedCapability>,
    source: &Value,
    key: &str,
    name: &str,
    kind: CapabilityKind,
    unit: Option<&str>,
    writable: bool,
    divisor: f64,
) {
    let Some(value) = source.get(key).and_then(Value::as_f64) else {
        return;
    };
    output.push(number(name, kind, value / divisor, unit, writable));
}

#[allow(clippy::too_many_arguments)]
fn add_first_number(
    output: &mut Vec<ObservedCapability>,
    source: &Value,
    keys: &[&str],
    name: &str,
    kind: CapabilityKind,
    unit: Option<&str>,
    divisors: &[f64],
) {
    for (key, divisor) in keys.iter().zip(divisors) {
        if let Some(value) = source.get(key).and_then(Value::as_f64) {
            output.push(number(name, kind, value / divisor, unit, false));
            break;
        }
    }
}

fn value_bool(value: &Value) -> Option<bool> {
    value
        .as_bool()
        .or_else(|| value.as_i64().map(|value| value != 0))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_discovery_uses_the_device_identity_instead_of_its_ip() {
        let candidate = legacy_candidate(
            "192.0.2.42",
            &json!({"system":{"get_sysinfo":{"err_code":0,"deviceId":"AA:BB:CC:DD","alias":"Desk plug","model":"HS110"}}}),
        )
        .expect("candidate");
        assert_eq!(candidate.id, "aabbccdd");
        assert_eq!(candidate.host, "192.0.2.42");
        assert_eq!(candidate.protocol, "legacy");
    }

    fn config(protocol: &str) -> TpLinkDeviceConfig {
        TpLinkDeviceConfig {
            id: "plug".into(),
            name: "Desk plug".into(),
            host: "192.0.2.10".into(),
            protocol: protocol.into(),
            ..TpLinkDeviceConfig::default()
        }
    }

    #[test]
    fn maps_legacy_switch_and_scaled_emeter_values() {
        let response = json!({"system":{"get_sysinfo":{"err_code":0,"alias":"Desk plug","model":"HS110","relay_state":1,"rssi":-55}},"emeter":{"get_realtime":{"power_mw":42500,"total_wh":1250,"current_ma":250,"voltage_mv":230100}}});
        let snapshot = legacy_snapshot(&config("legacy"), &response).unwrap();
        assert!(
            snapshot
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Switch
                    && item.value == CapabilityValue::Boolean(true))
        );
        assert!(
            snapshot
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Power
                    && item.value == CapabilityValue::Number(42.5))
        );
    }

    #[test]
    fn builds_generation_specific_commands() {
        assert_eq!(
            command_payload(
                &config("legacy"),
                &CapabilityKind::Switch,
                "Switch",
                &CapabilityValue::Boolean(true)
            )
            .unwrap()
            .pointer("/system/set_relay_state/state"),
            Some(&json!(1))
        );
        assert_eq!(
            command_payload(
                &config("klap_v2"),
                &CapabilityKind::Brightness,
                "Brightness",
                &CapabilityValue::Number(75.0)
            )
            .unwrap()
            .pointer("/params/brightness"),
            Some(&json!(75))
        );
    }
}
