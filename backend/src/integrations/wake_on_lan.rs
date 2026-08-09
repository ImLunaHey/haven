use crate::config::WakeOnLanTargetConfig;
use anyhow::{Context, Result};
use std::net::{Ipv4Addr, SocketAddrV4};
use tokio::net::UdpSocket;

pub fn parse_mac(value: &str) -> Option<[u8; 6]> {
    let compact = value
        .chars()
        .filter(|character| !matches!(character, ':' | '-'))
        .collect::<String>();
    if compact.len() != 12
        || !compact
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return None;
    }
    let bytes = (0..6)
        .map(|index| u8::from_str_radix(&compact[index * 2..index * 2 + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    bytes.try_into().ok()
}

pub fn normalise_mac(value: &str) -> String {
    parse_mac(value).map_or_else(String::new, |bytes| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join(":")
    })
}

pub fn device_address(mac: &str) -> String {
    format!("wake-on-lan:{}", normalise_mac(mac))
}

pub fn magic_packet(mac: [u8; 6], secure_on: Option<[u8; 6]>) -> Vec<u8> {
    let mut packet = Vec::with_capacity(if secure_on.is_some() { 108 } else { 102 });
    packet.extend_from_slice(&[0xff; 6]);
    for _ in 0..16 {
        packet.extend_from_slice(&mac);
    }
    if let Some(password) = secure_on {
        packet.extend_from_slice(&password);
    }
    packet
}

pub async fn wake(target: &WakeOnLanTargetConfig) -> Result<()> {
    let mac = parse_mac(&target.mac).context("invalid Wake-on-LAN MAC address")?;
    let secure_on = if target.secure_on.is_empty() {
        None
    } else {
        Some(parse_mac(&target.secure_on).context("invalid SecureOn password")?)
    };
    let broadcast = target
        .broadcast
        .parse::<Ipv4Addr>()
        .context("invalid Wake-on-LAN broadcast address")?;
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .context("could not bind Wake-on-LAN socket")?;
    socket
        .set_broadcast(true)
        .context("could not enable Wake-on-LAN broadcast")?;
    socket
        .send_to(
            &magic_packet(mac, secure_on),
            SocketAddrV4::new(broadcast, target.port),
        )
        .await
        .context("could not send Wake-on-LAN packet")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalises_common_mac_formats() {
        let expected = [0x00, 0x11, 0x22, 0xaa, 0xbb, 0xcc];
        assert_eq!(parse_mac("00:11:22:AA:BB:CC"), Some(expected));
        assert_eq!(parse_mac("00-11-22-aa-bb-cc"), Some(expected));
        assert_eq!(normalise_mac("001122AABBCC"), "00:11:22:aa:bb:cc");
        assert_eq!(parse_mac("not-a-mac"), None);
    }

    #[test]
    fn builds_standard_and_secureon_magic_packets() {
        let mac = [0x00, 0x11, 0x22, 0xaa, 0xbb, 0xcc];
        let packet = magic_packet(mac, None);
        assert_eq!(packet.len(), 102);
        assert_eq!(&packet[..6], &[0xff; 6]);
        assert_eq!(&packet[6..12], &mac);
        assert_eq!(&packet[96..102], &mac);

        let secure = [1, 2, 3, 4, 5, 6];
        let packet = magic_packet(mac, Some(secure));
        assert_eq!(packet.len(), 108);
        assert_eq!(&packet[102..], &secure);
    }

    #[tokio::test]
    async fn sends_magic_packet_over_udp() {
        let receiver = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .expect("bind test receiver");
        let target = WakeOnLanTargetConfig {
            mac: "00:11:22:aa:bb:cc".into(),
            name: "Test host".into(),
            broadcast: Ipv4Addr::LOCALHOST.to_string(),
            port: receiver.local_addr().expect("receiver address").port(),
            ..WakeOnLanTargetConfig::default()
        };

        wake(&target).await.expect("send magic packet");
        let mut packet = [0_u8; 108];
        let (length, _) = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            receiver.recv_from(&mut packet),
        )
        .await
        .expect("packet timeout")
        .expect("receive packet");
        assert_eq!(length, 102);
        assert_eq!(&packet[..6], &[0xff; 6]);
    }
}
