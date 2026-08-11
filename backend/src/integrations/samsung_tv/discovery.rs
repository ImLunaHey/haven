use super::{SamsungTvCandidate, SamsungTvDevice, configured_candidate, rest};
use crate::config::SamsungTvConfig;
use anyhow::{Context, Result};
use futures::{StreamExt, stream};
use std::{collections::HashMap, net::SocketAddr, time::Duration};
use tokio::{net::UdpSocket, time::Instant};

const MULTICAST: &str = "239.255.255.250:1900";
const SEARCH_TARGETS: [&str; 3] = [
    "urn:samsung.com:device:RemoteControlReceiver:1",
    "urn:samsung.com:service:MainTVAgent2:1",
    "urn:schemas-upnp-org:service:RenderingControl:1",
];

pub(super) async fn discover(config: &SamsungTvConfig) -> Result<Vec<SamsungTvDevice>> {
    let mut candidates = config
        .devices
        .iter()
        .map(configured_candidate)
        .map(|candidate| (candidate.host.clone(), candidate))
        .collect::<HashMap<_, _>>();
    if config.discovery_enabled {
        for candidate in discover_candidates(config.search_seconds).await? {
            candidates
                .entry(candidate.host.clone())
                .or_insert(candidate);
        }
    }
    Ok(stream::iter(candidates.into_values())
        .map(|candidate| async move { rest::probe(&candidate, config.timeout_seconds).await })
        .buffer_unordered(8)
        .filter_map(|result| async move {
            match result {
                Ok(device) => Some(device),
                Err(error) => {
                    tracing::debug!(%error, "Samsung TV candidate did not expose a usable API");
                    None
                }
            }
        })
        .collect()
        .await)
}

async fn discover_candidates(search_seconds: u64) -> Result<Vec<SamsungTvCandidate>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind Samsung TV discovery socket")?;
    socket.set_multicast_ttl_v4(2)?;
    for target in SEARCH_TARGETS {
        socket
            .send_to(request(target, search_seconds).as_bytes(), MULTICAST)
            .await
            .context("could not send Samsung TV discovery")?;
    }
    let deadline = Instant::now() + Duration::from_secs(search_seconds + 1);
    let mut packet = [0_u8; 8_192];
    let mut devices = HashMap::new();
    loop {
        let received = tokio::time::timeout_at(deadline, socket.recv_from(&mut packet)).await;
        let Ok(Ok((length, source))) = received else {
            break;
        };
        if let Some(candidate) = parse_response(&packet[..length], source) {
            devices.entry(candidate.host.clone()).or_insert(candidate);
        }
    }
    Ok(devices.into_values().collect())
}

fn request(target: &str, mx: u64) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: {MULTICAST}\r\nMAN: \"ssdp:discover\"\r\nMX: {mx}\r\nST: {target}\r\nUSER-AGENT: Haven/0.1 SamsungTV/1.0\r\n\r\n"
    )
}

fn parse_response(packet: &[u8], source: SocketAddr) -> Option<SamsungTvCandidate> {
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
    let target = headers.get("st")?;
    if !SEARCH_TARGETS
        .iter()
        .any(|expected| expected.eq_ignore_ascii_case(target))
    {
        return None;
    }
    let location = reqwest::Url::parse(headers.get("location")?).ok()?;
    if location.host_str()?.parse::<std::net::IpAddr>().ok()? != source.ip()
        || !matches!(location.scheme(), "http" | "https")
    {
        return None;
    }
    Some(SamsungTvCandidate {
        configured_id: None,
        configured_name: None,
        host: source.ip().to_string(),
        port: 0,
        mac: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_expected_samsung_targets_from_the_advertised_host() {
        let source = "10.0.0.42:1900".parse().expect("source");
        let response = b"HTTP/1.1 200 OK\r\nST: urn:samsung.com:device:RemoteControlReceiver:1\r\nLOCATION: http://10.0.0.42:52235/dmr\r\n\r\n";
        assert_eq!(
            parse_response(response, source).expect("candidate").host,
            "10.0.0.42"
        );
        assert!(parse_response(response, "10.0.0.43:1900".parse().expect("other")).is_none());
        assert!(request(SEARCH_TARGETS[0], 3).contains("MX: 3"));
    }

    #[test]
    fn ignores_unrelated_renderers() {
        let response = b"HTTP/1.1 200 OK\r\nST: urn:schemas-upnp-org:device:MediaRenderer:1\r\nLOCATION: http://10.0.0.42/device.xml\r\n\r\n";
        assert!(parse_response(response, "10.0.0.42:1900".parse().expect("source")).is_none());
    }
}
