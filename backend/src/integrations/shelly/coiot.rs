use anyhow::{Context, Result, ensure};
use std::net::{IpAddr, Ipv4Addr};
use tokio::{net::UdpSocket, sync::mpsc, time::Duration};

const COIOT_PORT: u16 = 5683;
const COIOT_MULTICAST: Ipv4Addr = Ipv4Addr::new(224, 0, 1, 187);
const DEVICE_ID_OPTION: usize = 3332;
const MAX_DATAGRAM_BYTES: usize = 65_507;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoIoTNotification {
    pub sender: IpAddr,
    pub device_id: Option<String>,
}

pub async fn supervise_coiot(tx: mpsc::UnboundedSender<CoIoTNotification>) {
    loop {
        if let Err(error) = receive(&tx).await {
            tracing::warn!(%error, "Shelly Gen1 CoIoT listener stopped");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

async fn receive(tx: &mpsc::UnboundedSender<CoIoTNotification>) -> Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, COIOT_PORT))
        .await
        .context("could not bind Shelly CoIoT listener")?;
    socket
        .join_multicast_v4(COIOT_MULTICAST, Ipv4Addr::UNSPECIFIED)
        .context("could not join Shelly CoIoT multicast group")?;
    let mut buffer = vec![0; MAX_DATAGRAM_BYTES];
    loop {
        let (length, sender) = socket
            .recv_from(&mut buffer)
            .await
            .context("Shelly CoIoT receive failed")?;
        match parse(&buffer[..length], sender.ip()) {
            Ok(notification) => {
                if tx.send(notification).is_err() {
                    return Ok(());
                }
            }
            Err(error) => tracing::debug!(%error, %sender, "ignored invalid Shelly CoIoT message"),
        }
    }
}

fn parse(bytes: &[u8], sender: IpAddr) -> Result<CoIoTNotification> {
    ensure!(bytes.len() >= 5, "CoIoT message is truncated");
    ensure!(
        matches!(bytes[1], 30 | 69),
        "unsupported CoIoT message code"
    );
    let mut cursor = 4;
    let mut option_number = 0_usize;
    let mut device_id = None;
    let mut found_payload = false;
    while cursor < bytes.len() {
        if bytes[cursor] == 0xff {
            found_payload = cursor + 1 < bytes.len();
            break;
        }
        let header = bytes[cursor];
        cursor += 1;
        let delta = read_extended(header >> 4, bytes, &mut cursor)?;
        let length = read_extended(header & 0x0f, bytes, &mut cursor)?;
        option_number = option_number
            .checked_add(delta)
            .context("CoIoT option number overflow")?;
        let end = cursor
            .checked_add(length)
            .context("CoIoT option length overflow")?;
        ensure!(end <= bytes.len(), "CoIoT option is truncated");
        if option_number == DEVICE_ID_OPTION {
            device_id = std::str::from_utf8(&bytes[cursor..end])
                .ok()
                .and_then(normalize_device_id);
        }
        cursor = end;
    }
    ensure!(found_payload, "CoIoT message has no payload");
    Ok(CoIoTNotification { sender, device_id })
}

fn read_extended(nibble: u8, bytes: &[u8], cursor: &mut usize) -> Result<usize> {
    match nibble {
        value @ 0..=12 => Ok(usize::from(value)),
        13 => {
            let value = *bytes
                .get(*cursor)
                .context("truncated CoIoT extended option")?;
            *cursor += 1;
            Ok(usize::from(value) + 13)
        }
        14 => {
            let value = bytes
                .get(*cursor..*cursor + 2)
                .context("truncated CoIoT extended option")?;
            *cursor += 2;
            Ok(usize::from(u16::from_be_bytes([value[0], value[1]])) + 269)
        }
        _ => anyhow::bail!("invalid CoIoT option nibble"),
    }
}

fn normalize_device_id(value: &str) -> Option<String> {
    let identity = value.split('#').nth(1).unwrap_or(value);
    let identity = identity
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase();
    (!identity.is_empty()).then_some(identity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_gen1_device_identity_from_extended_coap_option() {
        let identity = b"X#ABCDEF";
        let mut packet = vec![0x50, 30, 0, 1, 0xe8, 0x0b, 0xf7];
        packet.extend_from_slice(identity);
        packet.extend_from_slice(b"\xff{\"G\":[]}");
        let message = parse(&packet, "10.0.0.42".parse().expect("address")).expect("message");
        assert_eq!(message.device_id.as_deref(), Some("abcdef"));
        assert_eq!(message.sender.to_string(), "10.0.0.42");
    }

    #[test]
    fn rejects_truncated_or_payload_free_messages() {
        assert!(parse(&[0x50, 30, 0, 1], IpAddr::V4(Ipv4Addr::LOCALHOST)).is_err());
        assert!(parse(&[0x50, 30, 0, 1, 0xff], IpAddr::V4(Ipv4Addr::LOCALHOST)).is_err());
    }
}
