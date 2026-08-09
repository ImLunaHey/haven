//! Parser for UniFi Network's undocumented local controller statistics response.
//! `poe_power` is not part of Ubiquiti's published Integration API contract, so
//! callers must treat this adapter as version-sensitive and fail closed.
use anyhow::{Context, Result};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct PoeReading {
    pub switch_id: String,
    pub switch_name: String,
    pub port_index: u16,
    pub name: String,
    pub power_w: f64,
}

impl PoeReading {
    pub fn address(&self) -> String {
        format!("unifi-poe:{}:{}", self.switch_id, self.port_index)
    }
}

pub fn parse_poe_readings(payload: &[u8]) -> Result<Vec<PoeReading>> {
    let document: Value = serde_json::from_slice(payload).context("invalid UniFi response")?;
    let devices = document
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| document.as_array())
        .context("UniFi response did not contain a device list")?;
    let mut readings = Vec::new();
    for device in devices {
        let switch_id = string_field(device, &["mac", "id", "_id"])
            .unwrap_or("unknown-switch")
            .replace(':', "")
            .to_lowercase();
        let switch_name = string_field(device, &["name", "model", "type"])
            .unwrap_or("UniFi switch")
            .to_string();
        if let Some(ports) = device.get("port_table").and_then(Value::as_array) {
            for port in ports {
                let Some(power_w) = number_field(port.get("poe_power")) else {
                    continue;
                };
                if !power_w.is_finite() || power_w < 0.0 {
                    continue;
                }
                let Some(port_index) = integer_field(port, &["port_idx", "port_index", "idx"])
                else {
                    continue;
                };
                readings.push(PoeReading {
                    switch_id: switch_id.clone(),
                    switch_name: switch_name.clone(),
                    port_index,
                    name: port_name(port, &switch_name, port_index),
                    power_w,
                });
            }
        }
        if let Some(ports) = device
            .pointer("/interfaces/ports")
            .and_then(Value::as_array)
        {
            for port in ports {
                let power = port
                    .pointer("/poe/powerConsumptionW")
                    .or_else(|| port.pointer("/poe/power_w"));
                let Some(power_w) = number_field(power) else {
                    continue;
                };
                let Some(port_index) = integer_field(port, &["idx", "portIdx", "port_index"])
                else {
                    continue;
                };
                readings.push(PoeReading {
                    switch_id: switch_id.clone(),
                    switch_name: switch_name.clone(),
                    port_index,
                    name: port_name(port, &switch_name, port_index),
                    power_w,
                });
            }
        }
    }
    readings.sort_by(|left, right| {
        left.switch_name
            .cmp(&right.switch_name)
            .then(left.port_index.cmp(&right.port_index))
    });
    readings.dedup_by(|left, right| {
        left.switch_id == right.switch_id && left.port_index == right.port_index
    });
    Ok(readings)
}

fn string_field<'a>(value: &'a Value, names: &[&str]) -> Option<&'a str> {
    names
        .iter()
        .find_map(|name| value.get(*name).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn integer_field(value: &Value, names: &[&str]) -> Option<u16> {
    names.iter().find_map(|name| {
        let value = value.get(*name)?;
        value
            .as_u64()
            .and_then(|number| u16::try_from(number).ok())
            .or_else(|| value.as_str()?.parse().ok())
    })
}

fn number_field(value: Option<&Value>) -> Option<f64> {
    let value = value?;
    value
        .as_f64()
        .or_else(|| value.as_str()?.trim().parse::<f64>().ok())
}

fn port_name(port: &Value, switch_name: &str, port_index: u16) -> String {
    string_field(port, &["client_name", "portconf_name", "name"])
        .map(str::to_string)
        .unwrap_or_else(|| format!("{switch_name} · Port {port_index}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_unifi_poe_power_numbers_and_strings() {
        let payload = br#"{
          "data": [{
            "_id": "switch-id",
            "mac": "AA:BB:CC:DD:EE:FF",
            "name": "Office Switch",
            "port_table": [
              {"port_idx": 1, "name": "Access Point", "poe_power": "6.42"},
              {"port_idx": 2, "poe_power": 3.1},
              {"port_idx": 3, "name": "Not PoE"}
            ]
          }]
        }"#;
        let readings = parse_poe_readings(payload).expect("valid UniFi payload");
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0].name, "Access Point");
        assert_eq!(readings[0].power_w, 6.42);
        assert_eq!(readings[0].address(), "unifi-poe:aabbccddeeff:1");
        assert_eq!(readings[1].name, "Office Switch · Port 2");
    }

    #[test]
    fn accepts_future_official_port_statistics_shape() {
        let payload = br#"[{"id":"switch","name":"PoE Switch","interfaces":{"ports":[
          {"idx":4,"name":"Camera","poe":{"powerConsumptionW":8.75}}
        ]}}]"#;
        let readings = parse_poe_readings(payload).expect("valid statistics payload");
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].port_index, 4);
        assert_eq!(readings[0].power_w, 8.75);
    }

    #[test]
    fn rejects_malformed_or_unbounded_power_values() {
        assert!(parse_poe_readings(b"not-json").is_err());
        let payload = br#"{"data":[{"mac":"switch","port_table":[
          {"port_idx":1,"poe_power":-1},{"port_idx":2,"poe_power":"NaN"}
        ]}]}"#;
        assert!(
            parse_poe_readings(payload)
                .expect("valid envelope")
                .is_empty()
        );
    }
}
