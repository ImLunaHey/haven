use super::{LightState, codec, commands::Command};
use crate::{
    config::parse_target,
    config::{LifxConfig, LifxDeviceConfig},
};
use anyhow::{Context, Result};
use std::{
    net::SocketAddr,
    sync::atomic::{AtomicU8, Ordering},
    time::Duration,
};
use tokio::net::UdpSocket;

pub struct LifxClient {
    endpoint: SocketAddr,
    target: [u8; 8],
    timeout: Duration,
    transition_ms: u32,
    sequence: AtomicU8,
}

impl LifxClient {
    pub fn new(device: &LifxDeviceConfig, config: &LifxConfig) -> Result<Self> {
        Ok(Self {
            endpoint: format!("{}:{}", device.host, device.port)
                .parse()
                .context("invalid LIFX endpoint")?,
            target: parse_target(&device.target).context("invalid LIFX target")?,
            timeout: Duration::from_secs(config.timeout_seconds),
            transition_ms: config.transition_ms,
            sequence: AtomicU8::new(0),
        })
    }
    pub(super) fn transition_ms(&self) -> u32 {
        self.transition_ms
    }
    pub(super) async fn light_state(&self) -> Result<LightState> {
        LightState::decode(&self.request(101, &[], 107, false).await?.payload)
    }
    pub(super) async fn send_command(&self, command: Command) -> Result<()> {
        let (message_type, payload) = match command {
            Command::Power(payload) => (21, payload),
            Command::Color(payload) => (102, payload),
        };
        self.request(message_type, &payload, 45, true).await?;
        Ok(())
    }
    async fn request(
        &self,
        message_type: u16,
        payload: &[u8],
        expected: u16,
        acknowledge: bool,
    ) -> Result<codec::Packet> {
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
        let bytes = codec::encode(self.target, sequence, message_type, payload, acknowledge)?;
        let socket = UdpSocket::bind("0.0.0.0:0")
            .await
            .context("could not bind LIFX socket")?;
        socket
            .connect(self.endpoint)
            .await
            .context("could not connect LIFX socket")?;
        socket
            .send(&bytes)
            .await
            .context("could not send LIFX packet")?;
        let mut response = [0_u8; 1024];
        let size = tokio::time::timeout(self.timeout, socket.recv(&mut response))
            .await
            .context("LIFX request timed out")?
            .context("could not receive LIFX packet")?;
        let packet = codec::decode(&response[..size])?;
        anyhow::ensure!(
            packet.message_type == expected,
            "LIFX returned unexpected packet type {}",
            packet.message_type
        );
        Ok(packet)
    }
}
