use super::{
    LightState, codec,
    commands::Command,
    device::{self, DeviceProfile, Firmware, Version},
    hev::{HevConfiguration, HevCycle, HevCycleResult, HevStatus},
};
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
    pub(super) async fn device_profile(&self) -> Result<DeviceProfile> {
        let (version, firmware, wifi, info) = tokio::join!(
            self.request(32, &[], 33, false),
            self.request(14, &[], 15, false),
            self.request(16, &[], 17, false),
            self.request(34, &[], 35, false),
        );
        DeviceProfile::resolve(
            Version::decode(&version?.payload)?,
            firmware
                .ok()
                .and_then(|packet| Firmware::decode(&packet.payload).ok()),
            wifi.ok()
                .and_then(|packet| device::decode_signal(&packet.payload).ok()),
            info.ok()
                .and_then(|packet| device::decode_uptime(&packet.payload).ok()),
        )
    }
    pub(super) async fn infrared_state(&self) -> Result<Option<f64>> {
        let packet = self.request_response(120, &[], false).await?;
        match packet.message_type {
            121 if packet.payload.len() >= 2 => Ok(Some(
                f64::from(u16::from_le_bytes([packet.payload[0], packet.payload[1]]))
                    / f64::from(u16::MAX)
                    * 100.0,
            )),
            223 => Ok(None),
            message_type => {
                anyhow::bail!("LIFX returned unexpected infrared packet type {message_type}")
            }
        }
    }
    pub(super) async fn hev_status(&self) -> Result<Option<HevStatus>> {
        let packet = self.request_response(142, &[], false).await?;
        let cycle = match packet.message_type {
            144 => HevCycle::decode(&packet.payload)?,
            223 => return Ok(None),
            message_type => {
                anyhow::bail!("LIFX returned unexpected HEV packet type {message_type}")
            }
        };
        let (configuration, last_result) = tokio::join!(
            self.request_response(145, &[], false),
            self.request_response(148, &[], false)
        );
        let configuration = configuration
            .ok()
            .filter(|packet| packet.message_type == 147)
            .and_then(|packet| HevConfiguration::decode(&packet.payload).ok());
        let last_result = last_result
            .ok()
            .filter(|packet| packet.message_type == 149)
            .and_then(|packet| HevCycleResult::decode(&packet.payload).ok());
        Ok(Some(HevStatus {
            cycle,
            configuration,
            last_result,
        }))
    }
    pub(super) async fn send_command(&self, command: Command) -> Result<()> {
        let (message_type, payload) = match command {
            Command::Power(payload) => (21, payload),
            Command::Color(payload) => (102, payload),
            Command::Infrared(payload) => (122, payload),
            Command::HevCycle(payload) => (143, payload),
            Command::HevConfiguration(payload) => (146, payload),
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
        let packet = self
            .request_response(message_type, payload, acknowledge)
            .await?;
        anyhow::ensure!(
            packet.message_type == expected,
            "LIFX returned unexpected packet type {}",
            packet.message_type
        );
        Ok(packet)
    }

    async fn request_response(
        &self,
        message_type: u16,
        payload: &[u8],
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
        codec::decode(&response[..size])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reads_infrared_brightness_from_supported_devices() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("endpoint");
        let task = tokio::spawn(async move {
            let mut request = [0_u8; 1024];
            let (size, peer) = server.recv_from(&mut request).await.expect("request");
            let packet = codec::decode(&request[..size]).expect("packet");
            assert_eq!(packet.message_type, 120);
            let response = codec::encode(packet.target, 0, 121, &32_768_u16.to_le_bytes(), false)
                .expect("response");
            server.send_to(&response, peer).await.expect("send");
        });
        let config = LifxConfig::default();
        let device = LifxDeviceConfig {
            id: "infrared".into(),
            name: "Infrared".into(),
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            target: "d0:73:d5:12:34:56".into(),
        };
        let value = LifxClient::new(&device, &config)
            .expect("client")
            .infrared_state()
            .await
            .expect("state")
            .expect("supported");
        assert!((value - 50.0).abs() < 0.01);
        task.await.expect("server");
    }

    #[tokio::test]
    async fn reads_hev_cycle_configuration_and_last_result() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("endpoint");
        let task = tokio::spawn(async move {
            let mut received = Vec::new();
            for _ in 0..3 {
                let mut request = [0_u8; 1024];
                let (size, peer) = server.recv_from(&mut request).await.expect("request");
                let packet = codec::decode(&request[..size]).expect("packet");
                received.push(packet.message_type);
                let (message_type, payload) = match packet.message_type {
                    142 => {
                        let mut payload = 3_600_u32.to_le_bytes().to_vec();
                        payload.extend_from_slice(&900_u32.to_le_bytes());
                        payload.push(1);
                        (144, payload)
                    }
                    145 => {
                        let mut payload = vec![1];
                        payload.extend_from_slice(&3_600_u32.to_le_bytes());
                        (147, payload)
                    }
                    148 => (149, vec![0]),
                    message_type => panic!("unexpected request {message_type}"),
                };
                let response = codec::encode(packet.target, 0, message_type, &payload, false)
                    .expect("response");
                server.send_to(&response, peer).await.expect("send");
            }
            received.sort_unstable();
            assert_eq!(received, vec![142, 145, 148]);
        });
        let config = LifxConfig::default();
        let device = LifxDeviceConfig {
            id: "clean".into(),
            name: "Clean".into(),
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            target: "d0:73:d5:12:34:56".into(),
        };
        let status = LifxClient::new(&device, &config)
            .expect("client")
            .hev_status()
            .await
            .expect("state")
            .expect("supported");
        assert_eq!(status.cycle.remaining_seconds, 900);
        assert_eq!(
            status
                .configuration
                .expect("configuration")
                .duration_seconds,
            3_600
        );
        assert_eq!(status.last_result, Some(HevCycleResult::Success));
        task.await.expect("server");
    }
}
