use super::client::LifxClient;
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Result, ensure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RelayState {
    pub index: u8,
    pub on: bool,
}

impl RelayState {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(payload.len() >= 3, "LIFX relay state was truncated");
        Ok(Self {
            index: payload[0],
            on: u16::from_le_bytes([payload[1], payload[2]]) > 0,
        })
    }
}

impl LifxClient {
    pub(super) async fn relay_state(&self, index: u8) -> Result<Option<RelayState>> {
        let packet = self.request_response(816, &[index], false).await?;
        match packet.message_type {
            818 => {
                let state = RelayState::decode(&packet.payload)?;
                ensure!(
                    state.index == index,
                    "LIFX returned the wrong relay channel"
                );
                Ok(Some(state))
            }
            223 => Ok(None),
            message_type => {
                anyhow::bail!("LIFX returned unexpected relay packet type {message_type}")
            }
        }
    }

    pub(super) async fn relay_states(&self, count: Option<u8>) -> Result<Vec<RelayState>> {
        let mut states = Vec::new();
        for index in 0..count.unwrap_or(8) {
            match self.relay_state(index).await {
                Ok(Some(state)) => states.push(state),
                Ok(None) if count.is_none() => break,
                Ok(None) => anyhow::bail!("configured LIFX relay channel {index} is unavailable"),
                Err(_) if count.is_none() && !states.is_empty() => break,
                Err(error) => return Err(error),
            }
        }
        ensure!(!states.is_empty(), "LIFX switch exposed no relay channels");
        Ok(states)
    }
}

pub(super) fn observation(state: RelayState) -> ObservedCapability {
    ObservedCapability {
        name: Some(format!("Channel {}", state.index + 1)),
        kind: CapabilityKind::SwitchChannel,
        value: CapabilityValue::Boolean(state.on),
        unit: None,
        writable: true,
        options: Vec::new(),
    }
}

pub(super) fn index_from_name(name: &str) -> Result<u8> {
    let number: u8 = name
        .strip_prefix("Channel ")
        .ok_or_else(|| anyhow::anyhow!("invalid switch channel name"))?
        .parse()?;
    ensure!((1..=8).contains(&number), "switch channel is out of range");
    Ok(number - 1)
}

pub(super) fn command(index: u8, value: &CapabilityValue) -> Result<Vec<u8>> {
    let on = value
        .boolean()
        .ok_or_else(|| anyhow::anyhow!("switch channel must be boolean"))?;
    let mut payload = vec![index];
    payload.extend_from_slice(&(if on { u16::MAX } else { 0 }).to_le_bytes());
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LifxConfig, LifxDeviceConfig};
    use tokio::net::UdpSocket;

    #[tokio::test]
    async fn reads_and_writes_individual_relay_channels() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("endpoint");
        let task = tokio::spawn(async move {
            for expected_type in [816, 817] {
                let mut request = [0_u8; 1024];
                let (size, peer) = server.recv_from(&mut request).await.expect("request");
                let packet = super::super::codec::decode(&request[..size]).expect("packet");
                assert_eq!(packet.message_type, expected_type);
                assert_eq!(packet.payload[0], 2);
                let (message_type, payload) = if expected_type == 816 {
                    (818, vec![2, 0xff, 0xff])
                } else {
                    assert_eq!(&packet.payload[1..3], &[0, 0]);
                    (45, Vec::new())
                };
                let response =
                    super::super::codec::encode(packet.target, 0, message_type, &payload, false)
                        .expect("response");
                server.send_to(&response, peer).await.expect("send");
            }
        });
        let device = LifxDeviceConfig {
            id: "switch".into(),
            name: "Switch".into(),
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            target: "d0:73:d5:12:34:56".into(),
            relay_count: Some(4),
        };
        let client = LifxClient::new(&device, &LifxConfig::default()).expect("client");
        assert_eq!(
            client.relay_state(2).await.expect("state"),
            Some(RelayState { index: 2, on: true })
        );
        client
            .send_command(super::super::commands::Command::Relay(
                command(2, &CapabilityValue::Boolean(false)).expect("command"),
            ))
            .await
            .expect("write");
        task.await.expect("server");
    }

    #[test]
    fn relay_state_maps_to_typed_switch_channel() {
        let state = RelayState::decode(&[2, 0xff, 0xff]).expect("relay");
        let value = observation(state);
        assert_eq!(value.name.as_deref(), Some("Channel 3"));
        assert_eq!(value.kind, CapabilityKind::SwitchChannel);
        assert_eq!(value.value, CapabilityValue::Boolean(true));
        assert_eq!(index_from_name("Channel 3").expect("index"), 2);
    }

    #[test]
    fn relay_commands_use_protocol_levels() {
        assert_eq!(
            command(1, &CapabilityValue::Boolean(false)).expect("off"),
            [1, 0, 0]
        );
        assert_eq!(
            command(1, &CapabilityValue::Boolean(true)).expect("on"),
            [1, 0xff, 0xff]
        );
    }
}
