use crate::config::{WizConfig, WizDeviceConfig};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{net::SocketAddr, time::Duration};
use tokio::net::UdpSocket;

pub struct WizClient {
    endpoint: SocketAddr,
    timeout: Duration,
}

impl WizClient {
    pub fn new(device: &WizDeviceConfig, config: &WizConfig) -> Result<Self> {
        Ok(Self {
            endpoint: format!("{}:{}", device.host, device.port)
                .parse()
                .context("invalid WiZ endpoint")?,
            timeout: Duration::from_secs(config.timeout_seconds),
        })
    }

    pub async fn get_pilot(&self) -> Result<Value> {
        let response = self
            .request(json!({"method":"getPilot","params":{}}))
            .await?;
        response
            .get("result")
            .cloned()
            .context("WiZ getPilot response omitted result")
    }

    pub async fn get_system_config(&self) -> Result<Value> {
        let response = self
            .request(json!({"method":"getSystemConfig","params":{}}))
            .await?;
        response
            .get("result")
            .cloned()
            .context("WiZ getSystemConfig response omitted result")
    }

    pub async fn set_pilot(&self, params: Value) -> Result<()> {
        let response = self
            .request(json!({"method":"setPilot","params":params}))
            .await?;
        anyhow::ensure!(response.get("error").is_none(), "WiZ rejected the command");
        Ok(())
    }

    async fn request(&self, payload: Value) -> Result<Value> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .await
            .context("could not bind WiZ UDP socket")?;
        socket
            .connect(self.endpoint)
            .await
            .context("could not connect WiZ UDP socket")?;
        let bytes = serde_json::to_vec(&payload).context("could not encode WiZ request")?;
        socket
            .send(&bytes)
            .await
            .context("could not send WiZ request")?;
        let mut response = vec![0_u8; 65_536];
        let received = tokio::time::timeout(self.timeout, socket.recv(&mut response))
            .await
            .context("WiZ request timed out")?
            .context("could not receive WiZ response")?;
        serde_json::from_slice(&response[..received]).context("WiZ response was not valid JSON")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn exchanges_bounded_local_udp_messages() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("address");
        let task = tokio::spawn(async move {
            let mut request = [0_u8; 1024];
            let (size, peer) = server.recv_from(&mut request).await.expect("receive");
            assert!(String::from_utf8_lossy(&request[..size]).contains("getPilot"));
            server
                .send_to(br#"{"method":"getPilot","result":{"state":true}}"#, peer)
                .await
                .expect("respond");
        });
        let device = WizDeviceConfig {
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            ..WizDeviceConfig::default()
        };
        let pilot = WizClient::new(&device, &WizConfig::default())
            .expect("client")
            .get_pilot()
            .await
            .expect("pilot");
        assert_eq!(pilot["state"], true);
        task.await.expect("server");
    }

    #[tokio::test]
    async fn requests_typed_system_metadata() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("address");
        let task = tokio::spawn(async move {
            let mut request = [0_u8; 1024];
            let (size, peer) = server.recv_from(&mut request).await.expect("receive");
            assert!(String::from_utf8_lossy(&request[..size]).contains("getSystemConfig"));
            server
                .send_to(
                    br#"{"result":{"moduleName":"ESP20_SHRGB_31","fwVersion":"1.32.0"}}"#,
                    peer,
                )
                .await
                .expect("respond");
        });
        let device = WizDeviceConfig {
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            ..WizDeviceConfig::default()
        };
        let system = WizClient::new(&device, &WizConfig::default())
            .expect("client")
            .get_system_config()
            .await
            .expect("system");
        assert_eq!(system["moduleName"], "ESP20_SHRGB_31");
        task.await.expect("server");
    }
}
