use anyhow::{Context, Result};
use std::{collections::HashMap, net::SocketAddr, time::Duration};
use tokio::{net::UdpSocket, time::Instant};

const MULTICAST: &str = "239.255.255.250:1900";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SearchResponse {
    pub(super) location: String,
    pub(super) source: SocketAddr,
}

pub(super) async fn search(search_seconds: u64) -> Result<Vec<SearchResponse>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind SSDP discovery socket")?;
    socket.set_multicast_ttl_v4(2)?;
    socket
        .send_to(request(search_seconds).as_bytes(), MULTICAST)
        .await
        .context("could not send SSDP discovery")?;
    let deadline = Instant::now() + Duration::from_secs(search_seconds + 1);
    let mut packet = [0_u8; 65_535];
    let mut responses = HashMap::new();
    loop {
        let received = tokio::time::timeout_at(deadline, socket.recv_from(&mut packet)).await;
        let Ok(Ok((length, source))) = received else {
            break;
        };
        if let Some(location) = parse_location(&packet[..length]) {
            responses
                .entry(location.clone())
                .or_insert(SearchResponse { location, source });
        }
    }
    Ok(responses.into_values().collect())
}

fn request(mx: u64) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: {MULTICAST}\r\nMAN: \"ssdp:discover\"\r\nMX: {mx}\r\nST: upnp:rootdevice\r\nUSER-AGENT: Haven/0.1 UPnP/2.0\r\n\r\n"
    )
}

fn parse_location(packet: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(packet).ok()?;
    let mut lines = text.lines();
    let status = lines.next()?.trim();
    if !status.starts_with("HTTP/1.1 200") && !status.starts_with("HTTP/1.0 200") {
        return None;
    }
    lines.find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("location")
            .then(|| value.trim().to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_contains_required_ssdp_headers() {
        let value = request(3);
        assert!(value.ends_with("\r\n\r\n"));
        assert!(value.contains("MAN: \"ssdp:discover\""));
        assert!(value.contains("ST: upnp:rootdevice"));
    }

    #[test]
    fn parses_case_insensitive_location() {
        assert_eq!(
            parse_location(b"HTTP/1.1 200 OK\r\nLoCaTiOn: http://10.0.0.1/root.xml\r\n\r\n")
                .as_deref(),
            Some("http://10.0.0.1/root.xml")
        );
        assert!(parse_location(b"NOTIFY * HTTP/1.1\r\nLOCATION: http://10.0.0.1\r\n").is_none());
    }
}
