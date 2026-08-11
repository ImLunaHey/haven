use crate::config::WizDeviceConfig;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{collections::HashMap, net::IpAddr, time::Duration};
use tokio::net::UdpSocket;

const PUSH_PORT: u16 = 38_900;

pub struct PushUpdate {
    pub device_id: String,
    pub state: Value,
}

pub struct PushListener {
    socket: UdpSocket,
    devices: HashMap<IpAddr, String>,
}

impl PushListener {
    pub async fn bind() -> Result<Self> {
        Self::bind_at((std::net::Ipv4Addr::UNSPECIFIED, PUSH_PORT)).await
    }

    async fn bind_at(address: impl tokio::net::ToSocketAddrs) -> Result<Self> {
        Ok(Self {
            socket: UdpSocket::bind(address)
                .await
                .context("could not bind WiZ push listener on UDP 38900")?,
            devices: HashMap::new(),
        })
    }

    pub async fn register(&mut self, devices: &[WizDeviceConfig]) -> Result<()> {
        let mut registered = HashMap::new();
        for device in devices {
            let endpoint = format!("{}:{}", device.host, device.port)
                .parse::<std::net::SocketAddr>()
                .context("invalid WiZ push endpoint")?;
            let local_ip = route_source_ip(endpoint).await?;
            let message = serde_json::to_vec(&json!({
                "method":"registration",
                "params":{"phoneIp":local_ip.to_string(),"register":true,"phoneMac":"020000484156"}
            }))?;
            self.socket
                .send_to(&message, endpoint)
                .await
                .with_context(|| format!("could not register WiZ push for {}", device.id))?;
            registered.insert(endpoint.ip(), device.id.clone());
        }
        self.devices = registered;
        Ok(())
    }

    pub async fn receive(&self, wait: Duration) -> Result<Option<PushUpdate>> {
        let mut buffer = [0_u8; 4_096];
        let received = tokio::time::timeout(wait, self.socket.recv_from(&mut buffer)).await;
        let Ok(received) = received else {
            return Ok(None);
        };
        let (size, source) = received.context("could not receive WiZ push update")?;
        Ok(parse_update(
            &buffer[..size],
            self.devices.get(&source.ip()),
        ))
    }
}

async fn route_source_ip(endpoint: std::net::SocketAddr) -> Result<IpAddr> {
    let bind = if endpoint.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(bind)
        .await
        .context("could not select WiZ route")?;
    socket
        .connect(endpoint)
        .await
        .context("could not select WiZ source address")?;
    Ok(socket.local_addr()?.ip())
}

fn parse_update(bytes: &[u8], device_id: Option<&String>) -> Option<PushUpdate> {
    let device_id = device_id?.clone();
    let message: Value = serde_json::from_slice(bytes).ok()?;
    (message.get("method")?.as_str()? == "syncPilot").then_some(())?;
    let state = message.get("params")?.as_object()?.clone();
    Some(PushUpdate {
        device_id,
        state: Value::Object(state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_sync_pilot_from_a_registered_device() {
        let id = "light-1".to_owned();
        let update = parse_update(
            br#"{"method":"syncPilot","params":{"mac":"AABBCCDDEEFF","state":true,"dimming":42}}"#,
            Some(&id),
        )
        .expect("update");
        assert_eq!(update.device_id, id);
        assert_eq!(update.state["dimming"], 42);
        assert!(parse_update(br#"{"method":"firstBeat","params":{}}"#, Some(&id)).is_none());
        assert!(parse_update(br#"{"method":"syncPilot","params":{}}"#, None).is_none());
    }

    #[tokio::test]
    async fn registration_uses_the_listener_socket_and_local_route() {
        let device = UdpSocket::bind("127.0.0.1:0").await.expect("device");
        let endpoint = device.local_addr().expect("endpoint");
        let mut listener = PushListener::bind_at("127.0.0.1:0")
            .await
            .expect("listener");
        listener
            .register(&[WizDeviceConfig {
                id: "light-1".into(),
                name: "Light".into(),
                host: endpoint.ip().to_string(),
                port: endpoint.port(),
            }])
            .await
            .expect("register");
        let mut buffer = [0_u8; 1024];
        let (size, _) = device.recv_from(&mut buffer).await.expect("message");
        let message: Value = serde_json::from_slice(&buffer[..size]).expect("json");
        assert_eq!(message["method"], "registration");
        assert_eq!(message["params"]["register"], true);
        assert_eq!(message["params"]["phoneIp"], "127.0.0.1");
    }
}
