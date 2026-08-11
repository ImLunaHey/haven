use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{collections::HashMap, net::Ipv4Addr, time::Duration};
use tokio::{net::UdpSocket, time::Instant};

use crate::config::WizDeviceConfig;

const WIZ_PORT: u16 = 38_899;

pub(super) async fn discover(
    broadcast_address: Ipv4Addr,
    search_seconds: u64,
) -> Result<Vec<WizDeviceConfig>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind WiZ discovery socket")?;
    socket.set_broadcast(true)?;
    let payload = serde_json::to_vec(&json!({
        "method": "registration",
        "params": {"phoneMac":"020000484156","register":false,"phoneIp":"1.2.3.4","id":"1"}
    }))?;
    let destination = (broadcast_address, WIZ_PORT);
    let deadline = Instant::now() + Duration::from_secs(search_seconds);
    let mut next_send = Instant::now();
    let mut buffer = [0_u8; 4_096];
    let mut devices = HashMap::new();
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        if now >= next_send {
            socket
                .send_to(&payload, destination)
                .await
                .context("could not broadcast WiZ discovery")?;
            next_send = now + Duration::from_secs(1);
        }
        let receive_until = deadline.min(next_send);
        if let Ok(Ok((size, source))) =
            tokio::time::timeout_at(receive_until, socket.recv_from(&mut buffer)).await
            && let Some((id, name)) = parse_response(&buffer[..size])
        {
            devices.entry(id.clone()).or_insert(WizDeviceConfig {
                id,
                name,
                host: source.ip().to_string(),
                port: WIZ_PORT,
            });
        }
    }
    Ok(devices.into_values().collect())
}

fn parse_response(bytes: &[u8]) -> Option<(String, String)> {
    let response: Value = serde_json::from_slice(bytes).ok()?;
    let mac = response.get("result")?.get("mac")?.as_str()?;
    let normalized = mac
        .chars()
        .filter(|value| value.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase();
    if normalized.len() != 12 {
        return None;
    }
    let suffix = normalized.get(6..)?.to_ascii_uppercase();
    Some((format!("auto-{normalized}"), format!("WiZ {suffix}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_uses_mac_identity_and_a_consumer_fallback_name() {
        assert_eq!(
            parse_response(br#"{"method":"registration","result":{"mac":"A8:BB:50:12:34:56"}}"#),
            Some(("auto-a8bb50123456".into(), "WiZ 123456".into()))
        );
        assert!(parse_response(br#"{"result":{"mac":"short"}}"#).is_none());
    }
}
