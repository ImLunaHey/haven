//! Parser for UniFi Network's undocumented local controller statistics response.
//! `poe_power` is not part of Ubiquiti's published Integration API contract, so
//! callers must treat this adapter as version-sensitive and fail closed.
use crate::domain::{NetworkClient, NetworkInfrastructure, NetworkPort};
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct PoeReading {
    pub switch_id: String,
    pub switch_name: String,
    pub port_index: u16,
    pub name: String,
    pub power_w: f64,
}

#[derive(Debug, Clone)]
pub struct NetworkData {
    pub devices: Vec<NetworkInfrastructure>,
    pub clients: Vec<NetworkClient>,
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

pub fn parse_network_data(device_payload: &[u8], client_payload: &[u8]) -> Result<NetworkData> {
    let device_document: Value =
        serde_json::from_slice(device_payload).context("invalid UniFi device response")?;
    let client_document: Value =
        serde_json::from_slice(client_payload).context("invalid UniFi client response")?;
    let device_values =
        response_items(&device_document).context("UniFi response did not contain a device list")?;
    let client_values =
        response_items(&client_document).context("UniFi response did not contain a client list")?;

    let clients_by_switch_port: HashMap<(String, u16), String> = client_values
        .iter()
        .filter_map(|client| {
            let switch = string_field(client, &["sw_mac", "uplink_device_id"])?;
            let port = integer_field(client, &["sw_port", "uplink_remote_port"])?;
            let name = client_display_name(client);
            Some(((normalize_address(switch), port), name))
        })
        .collect();

    let mut names_by_address = HashMap::new();
    let mut devices = Vec::new();
    for device in device_values {
        let Some(raw_id) = string_field(device, &["mac", "id", "_id"]) else {
            continue;
        };
        let name = string_field(device, &["name", "model", "type"])
            .unwrap_or("UniFi device")
            .to_string();
        names_by_address.insert(normalize_address(raw_id), name.clone());
        let model = string_field(device, &["model", "type"])
            .unwrap_or("Unknown model")
            .to_string();
        let kind = device_kind(string_field(device, &["type"]).unwrap_or("device"));
        let poe_power_w = device
            .get("port_table")
            .and_then(Value::as_array)
            .map(|ports| {
                ports
                    .iter()
                    .filter_map(|port| number_field(port.get("poe_power")))
                    .filter(|power| power.is_finite() && *power >= 0.0)
                    .sum()
            })
            .unwrap_or_default();
        let normalized_id = normalize_address(raw_id);
        let mut ports = device
            .get("port_table")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|port| parse_network_port(port, &normalized_id, &clients_by_switch_port))
            .collect::<Vec<_>>();
        ports.sort_by_key(|port| port.index);
        devices.push(NetworkInfrastructure {
            id: opaque_id("device", raw_id),
            name,
            model,
            kind,
            ip_address: string_field(device, &["ip", "ip_address"]).map(str::to_string),
            online: online_state(device),
            firmware: string_field(device, &["version", "firmware_version"]).map(str::to_string),
            uptime_seconds: unsigned_field(device, &["uptime"]),
            client_count: unsigned_field(device, &["num_sta", "num_user"])
                .and_then(|count| u32::try_from(count).ok())
                .unwrap_or_default(),
            poe_power_w,
            download_bps: number_from_fields(device, &["rx_bytes-r", "rx_bytes_r"])
                .map(|bytes_per_second| bytes_per_second * 8.0)
                .unwrap_or_default(),
            upload_bps: number_from_fields(device, &["tx_bytes-r", "tx_bytes_r"])
                .map(|bytes_per_second| bytes_per_second * 8.0)
                .unwrap_or_default(),
            ports,
        });
    }

    let mut clients = Vec::new();
    for client in client_values {
        let Some(raw_id) = string_field(client, &["mac", "id", "_id"]) else {
            continue;
        };
        let vendor = string_field(client, &["oui", "vendor"]).map(str::to_string);
        let name = client_display_name(client);
        let is_wired = bool_field(client, &["is_wired"]).unwrap_or(false);
        let uplink_address = string_field(client, &["sw_mac", "ap_mac", "uplink_device_id"]);
        let uplink = uplink_address
            .and_then(|address| names_by_address.get(&normalize_address(address)))
            .cloned();
        clients.push(NetworkClient {
            id: opaque_id("client", raw_id),
            name,
            vendor,
            ip_address: string_field(client, &["ip", "ip_address"]).map(str::to_string),
            connection: if is_wired { "wired" } else { "wireless" }.into(),
            network: string_field(client, &["essid", "network", "vlan_name"]).map(str::to_string),
            connected_to: uplink,
            connected_to_id: uplink_address.map(|address| opaque_id("device", address)),
            signal_dbm: number_from_fields(client, &["signal", "rssi"])
                .filter(|signal| signal.is_finite())
                .map(|signal| signal.clamp(i16::MIN as f64, i16::MAX as f64) as i16),
            uptime_seconds: unsigned_field(client, &["uptime"]),
            download_bps: number_from_fields(client, &["rx_bytes-r", "rx_bytes_r"])
                .map(|bytes_per_second| bytes_per_second * 8.0)
                .unwrap_or_default(),
            upload_bps: number_from_fields(client, &["tx_bytes-r", "tx_bytes_r"])
                .map(|bytes_per_second| bytes_per_second * 8.0)
                .unwrap_or_default(),
        });
    }

    devices.sort_by(|left, right| {
        right
            .online
            .cmp(&left.online)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    clients.sort_by_key(|client| client.name.to_lowercase());
    Ok(NetworkData { devices, clients })
}

fn response_items(document: &Value) -> Option<&Vec<Value>> {
    document
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| document.as_array())
}

fn normalize_address(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .flat_map(char::to_lowercase)
        .collect()
}

fn opaque_id(kind: &str, value: &str) -> String {
    format!("{kind}:{}", normalize_address(value))
}

fn device_kind(value: &str) -> String {
    match value.to_ascii_lowercase().as_str() {
        "ugw" | "udm" => "gateway",
        "usw" => "switch",
        "uap" => "access_point",
        _ => "network_device",
    }
    .into()
}

fn online_state(value: &Value) -> bool {
    value.get("state").is_some_and(|state| {
        state.as_u64() == Some(1)
            || state.as_str().is_some_and(|state| {
                state.eq_ignore_ascii_case("online") || state.eq_ignore_ascii_case("connected")
            })
    })
}

fn client_display_name(client: &Value) -> String {
    string_field(client, &["name", "hostname"])
        .map(str::to_string)
        .or_else(|| string_field(client, &["oui", "vendor"]).map(str::to_string))
        .unwrap_or_else(|| "Unnamed client".into())
}

fn parse_network_port(
    port: &Value,
    switch_id: &str,
    clients_by_switch_port: &HashMap<(String, u16), String>,
) -> Option<NetworkPort> {
    let index = integer_field(port, &["port_idx", "port_index", "idx"])?;
    let speed_mbps = unsigned_field(port, &["speed", "speed_mbps"])
        .and_then(|speed| u32::try_from(speed).ok())
        .filter(|speed| *speed > 0);
    let up = bool_field(port, &["up"]).unwrap_or_else(|| {
        string_field(port, &["state"]).is_some_and(|state| {
            state.eq_ignore_ascii_case("up") || state.eq_ignore_ascii_case("online")
        }) || speed_mbps.is_some()
    });
    let poe_power_w = number_from_fields(port, &["poe_power", "poe_power_w"])
        .filter(|power| power.is_finite() && *power >= 0.0);
    let poe_enabled = bool_field(port, &["poe_enabled"]).unwrap_or_else(|| {
        string_field(port, &["poe_enable", "poe_mode"]).is_some_and(|mode| {
            !mode.eq_ignore_ascii_case("off") && !mode.eq_ignore_ascii_case("disabled")
        }) || poe_power_w.is_some_and(|power| power > 0.0)
    });

    Some(NetworkPort {
        index,
        name: string_field(port, &["portconf_name", "name"])
            .map(str::to_string)
            .unwrap_or_else(|| format!("Port {index}")),
        up,
        speed_mbps,
        poe_power_w,
        poe_enabled,
        client_name: clients_by_switch_port
            .get(&(switch_id.to_string(), index))
            .cloned(),
    })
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

fn unsigned_field(value: &Value, names: &[&str]) -> Option<u64> {
    names.iter().find_map(|name| {
        let value = value.get(*name)?;
        value
            .as_u64()
            .or_else(|| value.as_str()?.trim().parse().ok())
    })
}

fn number_from_fields(value: &Value, names: &[&str]) -> Option<f64> {
    names.iter().find_map(|name| number_field(value.get(*name)))
}

fn bool_field(value: &Value, names: &[&str]) -> Option<bool> {
    names.iter().find_map(|name| {
        let value = value.get(*name)?;
        value.as_bool().or_else(|| {
            value.as_u64().map(|value| value != 0).or_else(|| {
                value.as_str().and_then(|value| match value.trim() {
                    "1" | "true" | "TRUE" => Some(true),
                    "0" | "false" | "FALSE" => Some(false),
                    _ => None,
                })
            })
        })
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

    #[test]
    fn parses_network_infrastructure_and_connected_clients() {
        let devices = br#"{"data":[
          {"mac":"AA:BB:CC:DD:EE:01","name":"Gateway","model":"UDM","type":"ugw","state":1,"ip":"10.0.0.1","version":"4.2.0","uptime":3600,"num_sta":2,"rx_bytes-r":1200,"tx_bytes-r":450},
          {"mac":"AA:BB:CC:DD:EE:02","name":"Lounge Switch","model":"USW-8","type":"usw","state":1,"ip":"10.0.0.2","port_table":[{"port_idx":1,"name":"Apple TV","up":true,"speed":1000,"poe_power":"7.2","poe_enable":"auto"},{"port_idx":2,"name":"Access Point","up":false,"poe_power":2.3}]}
        ]}"#;
        let clients = br#"{"data":[
          {"mac":"00:11:22:33:44:55","hostname":"Apple-TV","oui":"Apple","ip":"10.0.0.20","is_wired":true,"sw_mac":"AA:BB:CC:DD:EE:02","sw_port":1,"network":"Main","uptime":600,"rx_bytes-r":800,"tx_bytes-r":200},
          {"mac":"00:11:22:33:44:66","name":"Phone","is_wired":false,"ap_mac":"AA:BB:CC:DD:EE:01","essid":"Home","signal":-54}
        ]}"#;

        let parsed = parse_network_data(devices, clients).expect("valid network data");
        assert_eq!(parsed.devices.len(), 2);
        assert_eq!(parsed.clients.len(), 2);
        assert_eq!(parsed.devices[1].poe_power_w, 9.5);
        assert_eq!(parsed.devices[1].ports.len(), 2);
        assert_eq!(parsed.devices[1].ports[0].speed_mbps, Some(1_000));
        assert_eq!(
            parsed.devices[1].ports[0].client_name.as_deref(),
            Some("Apple-TV")
        );
        assert!(parsed.devices[1].ports[0].poe_enabled);
        assert_eq!(parsed.clients[0].name, "Apple-TV");
        assert_eq!(
            parsed.clients[0].connected_to.as_deref(),
            Some("Lounge Switch")
        );
        assert_eq!(
            parsed.clients[0].connected_to_id.as_deref(),
            Some("device:aabbccddee02")
        );
        assert_eq!(parsed.clients[1].signal_dbm, Some(-54));
    }
}
