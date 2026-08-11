use anyhow::{Context, Result};
use std::{collections::HashMap, net::SocketAddr, time::Duration};
use tokio::{net::UdpSocket, time::Instant};

use super::RokuDevice;

const MULTICAST: &str = "239.255.255.250:1900";

pub(super) async fn discover(search_seconds: u64) -> Result<Vec<RokuDevice>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind Roku discovery socket")?;
    socket.set_multicast_ttl_v4(2)?;
    socket
        .send_to(request(search_seconds).as_bytes(), MULTICAST)
        .await
        .context("could not send Roku discovery")?;
    let deadline = Instant::now() + Duration::from_secs(search_seconds + 1);
    let mut packet = [0_u8; 8_192];
    let mut devices = HashMap::new();
    loop {
        let received = tokio::time::timeout_at(deadline, socket.recv_from(&mut packet)).await;
        let Ok(Ok((length, source))) = received else {
            break;
        };
        if let Some(device) = parse_response(&packet[..length], source) {
            devices.entry(device.id.clone()).or_insert(device);
        }
    }
    Ok(devices.into_values().collect())
}

fn request(mx: u64) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: {MULTICAST}\r\nMAN: \"ssdp:discover\"\r\nMX: {mx}\r\nST: roku:ecp\r\nUSER-AGENT: Haven/0.1 RokuECP/1.0\r\n\r\n"
    )
}

fn parse_response(packet: &[u8], source: SocketAddr) -> Option<RokuDevice> {
    let text = std::str::from_utf8(packet).ok()?;
    let mut lines = text.lines();
    let status = lines.next()?.trim();
    if !status.starts_with("HTTP/1.1 200") && !status.starts_with("HTTP/1.0 200") {
        return None;
    }
    let headers = lines
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        })
        .collect::<HashMap<_, _>>();
    if !headers
        .get("st")
        .is_some_and(|value| value.eq_ignore_ascii_case("roku:ecp"))
    {
        return None;
    }
    let id = headers.get("usn")?.trim_start_matches("uuid:").trim();
    if id.is_empty()
        || id.len() > 128
        || !id
            .chars()
            .all(|value| value.is_ascii_alphanumeric() || matches!(value, '-' | '_'))
    {
        return None;
    }
    let location = reqwest::Url::parse(headers.get("location")?).ok()?;
    let host = location.host_str()?.parse::<std::net::IpAddr>().ok()?;
    if host != source.ip()
        || location.scheme() != "http"
        || location.port_or_known_default()? != 8060
    {
        return None;
    }
    Some(RokuDevice {
        id: id.to_ascii_lowercase(),
        base_url: format!("http://{}:8060", source.ip()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_is_protocol_specific_and_validates_the_sender() {
        let source = "10.0.0.8:1900".parse().expect("source");
        let response = b"HTTP/1.1 200 OK\r\nST: roku:ecp\r\nUSN: uuid:roku-123\r\nLOCATION: http://10.0.0.8:8060/\r\n\r\n";
        let device = parse_response(response, source).expect("Roku");
        assert_eq!(device.id, "roku-123");
        assert_eq!(device.base_url, "http://10.0.0.8:8060");
        assert!(parse_response(response, "10.0.0.9:1900".parse().expect("other")).is_none());
        assert!(request(3).contains("ST: roku:ecp"));
    }
}
