use super::codec;
use crate::config::LifxDeviceConfig;
use anyhow::{Context, Result, ensure};
use std::{collections::HashMap, net::Ipv4Addr, time::Duration};
use tokio::{net::UdpSocket, time::Instant};

const DEFAULT_PORT: u16 = 56_700;

pub(super) async fn discover(
    broadcast_address: Ipv4Addr,
    search_seconds: u64,
) -> Result<Vec<LifxDeviceConfig>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind LIFX discovery socket")?;
    socket.set_broadcast(true)?;
    let destination = (broadcast_address, DEFAULT_PORT);
    let deadline = Instant::now() + Duration::from_secs(search_seconds);
    let mut next_send = Instant::now();
    let mut sequence = 0_u8;
    let mut buffer = [0_u8; 1_024];
    let mut devices = HashMap::new();
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        if now >= next_send {
            socket
                .send_to(&codec::encode_discovery(sequence)?, destination)
                .await
                .context("could not broadcast LIFX discovery")?;
            sequence = sequence.wrapping_add(1);
            next_send = now + Duration::from_secs(1);
        }
        let receive_until = deadline.min(next_send);
        if let Ok(Ok((size, source))) =
            tokio::time::timeout_at(receive_until, socket.recv_from(&mut buffer)).await
            && let Ok(device) = parse_response(&buffer[..size], source.ip().to_string())
        {
            devices.insert(device.target.clone(), device);
        }
    }
    Ok(devices.into_values().collect())
}

fn parse_response(bytes: &[u8], host: String) -> Result<LifxDeviceConfig> {
    let packet = codec::decode(bytes)?;
    ensure!(packet.message_type == 3, "not a LIFX StateService response");
    ensure!(packet.payload.len() >= 5, "LIFX StateService was truncated");
    ensure!(packet.payload[0] == 1, "LIFX service was not UDP");
    ensure!(packet.target[6..] == [0, 0], "invalid LIFX target padding");
    let target = packet.target[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(":");
    let compact = target.replace(':', "");
    let port = u32::from_le_bytes(packet.payload[1..5].try_into()?)
        .try_into()
        .context("LIFX service port exceeded UDP range")?;
    ensure!(port > 0, "LIFX service port was zero");
    Ok(LifxDeviceConfig {
        id: format!("auto-{compact}"),
        name: format!("LIFX {}", compact[6..].to_ascii_uppercase()),
        host,
        port,
        target,
        relay_count: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_service_yields_stable_mac_identity_and_advertised_port() {
        let mut response = codec::encode(
            [0xd0, 0x73, 0xd5, 0x12, 0x34, 0x56, 0, 0],
            1,
            3,
            &[1, 124, 221, 0, 0],
            false,
        )
        .expect("response");
        response[22] = 0;
        let device = parse_response(&response, "10.0.0.61".into()).expect("device");
        assert_eq!(device.id, "auto-d073d5123456");
        assert_eq!(device.name, "LIFX 123456");
        assert_eq!(device.target, "d0:73:d5:12:34:56");
        assert_eq!(device.port, 56_700);
    }
}
