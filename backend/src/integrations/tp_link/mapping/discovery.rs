use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TpLinkCandidate {
    pub id: String,
    pub name: String,
    pub host: String,
    pub model: Option<String>,
    pub protocol: String,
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
    let id = hardware_id(info)?;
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

pub fn smart_candidate(host: &str, response: &Value) -> Option<TpLinkCandidate> {
    let result = response.get("result")?;
    if result
        .get("error_code")
        .and_then(Value::as_i64)
        .unwrap_or_default()
        != 0
    {
        return None;
    }
    let scheme = result.get("mgt_encrypt_schm")?;
    if scheme
        .get("encrypt_type")
        .and_then(Value::as_str)
        .is_none_or(|value| !value.eq_ignore_ascii_case("KLAP"))
    {
        return None;
    }
    let id = hardware_id(result)?;
    let model = result
        .get("device_model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 100)
        .map(str::to_owned);
    let name = result
        .get("device_name")
        .and_then(Value::as_str)
        .and_then(display_name)
        .or_else(|| model.clone())
        .unwrap_or_else(|| "TP-Link device".into());
    let protocol = if scheme.get("lv").and_then(Value::as_u64) == Some(2) {
        "klap_v2"
    } else {
        "klap"
    };
    Some(TpLinkCandidate {
        id,
        name,
        host: host.into(),
        model,
        protocol: protocol.into(),
    })
}

fn display_name(value: &str) -> Option<String> {
    let value = value.trim();
    let decoded = STANDARD
        .decode(value)
        .ok()
        .and_then(|decoded| String::from_utf8(decoded).ok())
        .filter(|decoded| decoded.chars().all(|character| !character.is_control()));
    let name = decoded.as_deref().unwrap_or(value).trim();
    (!name.is_empty() && name.len() <= 100 && !name.chars().any(char::is_control))
        .then(|| name.into())
}

pub(super) fn hardware_id(info: &Value) -> Option<String> {
    ["device_id", "deviceId", "mac", "mic_mac"]
        .into_iter()
        .find_map(|key| info.get(key).and_then(Value::as_str))
        .and_then(normalize_id)
}

fn normalize_id(value: &str) -> Option<String> {
    let id = value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_lowercase())
        .take(80)
        .collect::<String>();
    (!id.is_empty()).then_some(id)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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

    #[test]
    fn encrypted_discovery_reports_klap_identity_and_generation() {
        let candidate = smart_candidate(
            "192.0.2.43",
            &json!({"result":{"error_code":0,"device_id":"AA-BB-CC-DD","device_name":"Hall plug","device_model":"P110(UK)","mgt_encrypt_schm":{"encrypt_type":"KLAP","lv":2}}}),
        )
        .expect("candidate");
        assert_eq!(candidate.id, "aabbccdd");
        assert_eq!(candidate.host, "192.0.2.43");
        assert_eq!(candidate.protocol, "klap_v2");
        assert_eq!(candidate.name, "Hall plug");
    }
}
