use anyhow::{Context, Result};
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4},
};
use tokio::net::UdpSocket;
use uuid::Uuid;

const MULTICAST_ADDRESS: Ipv4Addr = Ipv4Addr::new(239, 255, 255, 250);
const MULTICAST_PORT: u16 = 1900;
const PRESENCE_TYPE: &str = "urn:schemas-microsoft-com:nhed:presence:1";
const ATTRIBUTES_TYPE: &str = "urn:schemas-microsoft-com:nhed:attributes";
const MAX_PACKET_BYTES: usize = 4_096;
const MAX_LEASE_SECONDS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Presence {
    pub(crate) service_id: String,
    pub(crate) device_id: String,
    pub(crate) firmware_version: String,
    pub(crate) source_ip: IpAddr,
    pub(crate) lease_seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Announcement {
    Alive(Presence),
    Byebye { service_id: String },
}

pub(crate) fn bind_listener() -> Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
        .context("could not create Xbox 360 presence socket")?;
    socket
        .set_reuse_address(true)
        .context("could not enable Xbox 360 presence socket reuse")?;
    socket
        .bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, MULTICAST_PORT).into())
        .context("could not bind Xbox 360 presence socket")?;
    socket
        .join_multicast_v4(&MULTICAST_ADDRESS, &Ipv4Addr::UNSPECIFIED)
        .context("could not join Xbox 360 presence multicast group")?;
    socket
        .set_nonblocking(true)
        .context("could not make Xbox 360 presence socket non-blocking")?;
    let socket: std::net::UdpSocket = socket.into();
    UdpSocket::from_std(socket).context("could not attach Xbox 360 presence socket to runtime")
}

pub(crate) fn parse_announcement(packet: &[u8], source: SocketAddr) -> Option<Announcement> {
    if packet.is_empty() || packet.len() > MAX_PACKET_BYTES || !valid_source(source.ip()) {
        return None;
    }
    let text = std::str::from_utf8(packet).ok()?;
    let mut lines = text.lines();
    if !lines
        .next()?
        .trim()
        .eq_ignore_ascii_case("NOTIFY * HTTP/1.1")
    {
        return None;
    }
    let headers = parse_headers(lines)?;
    if !header_is(&headers, "host", "239.255.255.250:1900")
        || !header_is(&headers, "nt", PRESENCE_TYPE)
        || !header_is(&headers, "location", "*")
    {
        return None;
    }
    let service_id = parse_uuid(headers.get("usn")?.split("::").next()?)?;
    match headers.get("nts")?.to_ascii_lowercase().as_str() {
        "ssdp:byebye" => Some(Announcement::Byebye { service_id }),
        "ssdp:alive" => parse_alive(headers, service_id, source.ip()).map(Announcement::Alive),
        _ => None,
    }
}

fn parse_headers<'a>(lines: impl Iterator<Item = &'a str>) -> Option<HashMap<String, String>> {
    let mut headers = HashMap::new();
    for line in lines.take(32) {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            break;
        }
        if line.len() > 512 {
            return None;
        }
        let (name, value) = line.split_once(':')?;
        let name = name.trim().to_ascii_lowercase();
        if name.is_empty() || headers.contains_key(&name) {
            return None;
        }
        headers.insert(name, value.trim().to_owned());
    }
    Some(headers)
}

fn parse_alive(
    headers: HashMap<String, String>,
    service_id: String,
    source_ip: IpAddr,
) -> Option<Presence> {
    if !headers
        .get("server")?
        .to_ascii_lowercase()
        .split_ascii_whitespace()
        .any(|token| token.starts_with("xbox/"))
    {
        return None;
    }
    let lease_seconds = parse_max_age(headers.get("cache-control")?)?.min(MAX_LEASE_SECONDS);
    let attributes = parse_attributes(headers.get("al")?)?;
    if !attributes
        .get("type")
        .is_some_and(|value| value.eq_ignore_ascii_case("X02"))
    {
        return None;
    }
    let device_id = parse_uuid(attributes.get("udn")?)?;
    let firmware_version = attributes.get("firmwarever")?.trim();
    if firmware_version.is_empty()
        || firmware_version.len() > 64
        || !firmware_version
            .chars()
            .all(|value| value.is_ascii_alphanumeric() || matches!(value, '.' | '-' | '_'))
    {
        return None;
    }
    Some(Presence {
        service_id,
        device_id,
        firmware_version: firmware_version.into(),
        source_ip,
        lease_seconds,
    })
}

fn parse_attributes(value: &str) -> Option<HashMap<String, String>> {
    let value = value.strip_prefix('<')?.strip_suffix('>')?;
    let (kind, query) = value.split_once('?')?;
    if !kind.eq_ignore_ascii_case(ATTRIBUTES_TYPE) {
        return None;
    }
    let mut attributes = HashMap::new();
    for field in query.split('&') {
        let (name, value) = field.split_once('=')?;
        if name.is_empty()
            || value.is_empty()
            || name.len() > 32
            || value.len() > 128
            || name.contains('%')
            || value.contains('%')
            || attributes
                .insert(name.to_ascii_lowercase(), value.into())
                .is_some()
        {
            return None;
        }
    }
    Some(attributes)
}

fn parse_max_age(value: &str) -> Option<u64> {
    value.split(',').find_map(|part| {
        let (name, seconds) = part.trim().split_once('=')?;
        name.trim().eq_ignore_ascii_case("max-age").then(|| {
            seconds
                .trim()
                .trim_matches('"')
                .parse::<u64>()
                .ok()
                .filter(|seconds| *seconds > 0)
        })?
    })
}

fn parse_uuid(value: &str) -> Option<String> {
    let value = value.trim();
    let value = value
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("uuid:"))
        .then(|| &value[5..])?;
    Uuid::parse_str(value).ok().map(|value| value.to_string())
}

fn header_is(headers: &HashMap<String, String>, name: &str, expected: &str) -> bool {
    headers
        .get(name)
        .is_some_and(|value| value.eq_ignore_ascii_case(expected))
}

fn valid_source(source: IpAddr) -> bool {
    match source {
        IpAddr::V4(source) => source.is_private() || source.is_link_local() || source.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALIVE: &[u8] = b"NOTIFY * HTTP/1.1\r\nHOST:239.255.255.250:1900\r\nNT:urn:schemas-microsoft-com:nhed:presence:1\r\nNTS:ssdp:alive\r\nLOCATION:*\r\nCACHE-CONTROL:max-age=4\r\nAL:<urn:schemas-microsoft-com:nhed:attributes?type=X02&firmwarever=2.0.17559.0&udn=uuid:10000000-0000-0000-0200-00125A8A0960>\r\nUSN:uuid:00000000-0000-0000-0200-00125A8A0960::urn:schemas-microsoft-com:nhed:presence:1\r\nSERVER:dashboard/1.0 UpnP/1.0 xbox/2.0\r\n\r\n";

    #[test]
    fn parses_documented_xbox_360_alive_announcement() {
        let source = "10.0.0.42:1900".parse().expect("source");
        let Announcement::Alive(presence) =
            parse_announcement(ALIVE, source).expect("announcement")
        else {
            panic!("expected alive announcement");
        };
        assert_eq!(presence.lease_seconds, 4);
        assert_eq!(presence.firmware_version, "2.0.17559.0");
        assert_eq!(presence.device_id, "10000000-0000-0000-0200-00125a8a0960");
        assert_ne!(presence.device_id, presence.service_id);
    }

    #[test]
    fn parses_documented_byebye_without_requiring_alive_headers() {
        let packet = b"NOTIFY * HTTP/1.1\r\nHOST:239.255.255.250:1900\r\nNT:urn:schemas-microsoft-com:nhed:presence:1\r\nNTS:ssdp:byebye\r\nLOCATION:*\r\nUSN:uuid:00000000-0000-0000-0200-00125A8A0960::urn:schemas-microsoft-com:nhed:presence:1\r\n\r\n";
        assert_eq!(
            parse_announcement(packet, "10.0.0.42:1900".parse().expect("source")),
            Some(Announcement::Byebye {
                service_id: "00000000-0000-0000-0200-00125a8a0960".into()
            })
        );
    }

    #[test]
    fn rejects_search_responses_other_devices_and_non_lan_senders() {
        let source = "10.0.0.42:1900".parse().expect("source");
        assert!(
            parse_announcement(
                b"HTTP/1.1 200 OK\r\nLOCATION:http://10.0.0.42/\r\n\r\n",
                source
            )
            .is_none()
        );
        let other = String::from_utf8(ALIVE.to_vec())
            .expect("text")
            .replace("type=X02", "type=PC01");
        assert!(parse_announcement(other.as_bytes(), source).is_none());
        assert!(parse_announcement(ALIVE, "203.0.113.4:1900".parse().expect("public")).is_none());
    }
}
