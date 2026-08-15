use std::{sync::Arc, time::Duration};

use futures::StreamExt;
use reqwest::{StatusCode, Url};
use serde::Deserialize;
use serde_json::Value;
use thiserror::Error;
use tokio::sync::Mutex;

use crate::config::NukiBridgeConfig;

use super::{Command, DeviceSnapshot, StateSnapshot};

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_DEVICES: usize = 256;

#[derive(Debug, Error)]
pub enum NukiError {
    #[error("Nuki bridge rejected its API token")]
    Authentication,
    #[error("Nuki bridge rate limited the request")]
    RateLimited,
    #[error("Nuki access device is offline")]
    Offline,
    #[error("Nuki access device was not found")]
    NotFound,
    #[error("Nuki bridge returned HTTP {0}")]
    Http(StatusCode),
    #[error("Nuki bridge request failed")]
    Request,
    #[error("Nuki bridge returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Nuki bridge rejected the operation: {0}")]
    Rejected(String),
}

#[derive(Debug, Clone)]
pub struct BridgeInventory {
    pub config_id: String,
    pub identity: String,
    pub name: String,
    pub model: String,
    pub firmware: Option<String>,
    pub server_connected: Option<bool>,
    pub devices: Vec<DeviceSnapshot>,
    pub skipped_devices: usize,
}

#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: Url,
    token: String,
    config_id: String,
    configured_name: String,
    request_gate: Arc<Mutex<()>>,
}

impl Client {
    pub fn new(config: &NukiBridgeConfig, timeout_seconds: u64) -> Result<Self, NukiError> {
        let base_url = Url::parse(config.host.trim())
            .map_err(|_| NukiError::InvalidResponse("invalid bridge origin".into()))?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .build()
            .map_err(|_| NukiError::Request)?;
        Ok(Self {
            http,
            base_url,
            token: config.token.clone(),
            config_id: config.id.clone(),
            configured_name: config.name.clone(),
            request_gate: Arc::new(Mutex::new(())),
        })
    }

    pub async fn inventory(&self) -> Result<BridgeInventory, NukiError> {
        let info = self.get_json("info", &[]).await?;
        let identity = bridge_identity(&info).ok_or_else(|| {
            NukiError::InvalidResponse("bridge info is missing hardware and server ids".into())
        })?;
        let list = self.get_json("list", &[]).await?;
        let entries = list
            .as_array()
            .ok_or_else(|| NukiError::InvalidResponse("device list is not an array".into()))?;
        if entries.len() > MAX_DEVICES {
            return Err(NukiError::InvalidResponse(
                "device list exceeds the 256-device limit".into(),
            ));
        }
        let mut devices = Vec::new();
        let mut skipped_devices = 0;
        for entry in entries {
            match DeviceSnapshot::from_value(&self.config_id, &identity, entry.clone()) {
                Ok(device) => devices.push(device),
                Err(_) => skipped_devices += 1,
            }
        }
        Ok(BridgeInventory {
            config_id: self.config_id.clone(),
            identity,
            name: self.configured_name.clone(),
            model: match info.get("bridgeType").and_then(Value::as_u64) {
                Some(1) => "Nuki Bridge".into(),
                Some(2) => "Nuki software bridge".into(),
                _ => "Nuki bridge".into(),
            },
            firmware: info
                .pointer("/versions/firmwareVersion")
                .or_else(|| info.pointer("/versions/appVersion"))
                .and_then(Value::as_str)
                .map(str::to_owned),
            server_connected: info.get("serverConnected").and_then(Value::as_bool),
            devices,
            skipped_devices,
        })
    }

    pub async fn state(&self, device: &DeviceSnapshot) -> Result<StateSnapshot, NukiError> {
        let value = self
            .get_json(
                "lockState",
                &[
                    ("nukiId", device.nuki_id.to_string()),
                    ("deviceType", device.device_type.to_string()),
                ],
            )
            .await?;
        let state: StateSnapshot = serde_json::from_value(value)
            .map_err(|_| NukiError::InvalidResponse("lock state is malformed".into()))?;
        if state.success == Some(false) {
            return Err(NukiError::Rejected(
                "authoritative state read failed".into(),
            ));
        }
        Ok(state)
    }

    pub async fn command(
        &self,
        device: &DeviceSnapshot,
        command: Command,
    ) -> Result<StateSnapshot, NukiError> {
        let value = self
            .get_json(
                "lockAction",
                &[
                    ("nukiId", device.nuki_id.to_string()),
                    ("deviceType", device.device_type.to_string()),
                    ("action", command.action().to_string()),
                    ("nowait", "0".into()),
                ],
            )
            .await?;
        let result: OperationResult = serde_json::from_value(value)
            .map_err(|_| NukiError::InvalidResponse("lock action result is malformed".into()))?;
        if !result.success {
            return Err(NukiError::Rejected(
                result
                    .message
                    .unwrap_or_else(|| "unspecified failure".into()),
            ));
        }
        self.state(device).await
    }

    pub(super) async fn get_json(
        &self,
        endpoint: &str,
        parameters: &[(&str, String)],
    ) -> Result<Value, NukiError> {
        let _request = self.request_gate.lock().await;
        let mut url = self
            .base_url
            .join(endpoint)
            .map_err(|_| NukiError::InvalidResponse("invalid bridge endpoint".into()))?;
        {
            let mut query = url.query_pairs_mut();
            for (key, value) in parameters {
                query.append_pair(key, value);
            }
            query.append_pair("token", &self.token);
        }
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|_| NukiError::Request)?;
        match response.status() {
            StatusCode::UNAUTHORIZED => return Err(NukiError::Authentication),
            StatusCode::TOO_MANY_REQUESTS => return Err(NukiError::RateLimited),
            StatusCode::SERVICE_UNAVAILABLE => return Err(NukiError::Offline),
            StatusCode::NOT_FOUND => return Err(NukiError::NotFound),
            status if !status.is_success() => return Err(NukiError::Http(status)),
            _ => {}
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
        {
            return Err(NukiError::InvalidResponse(
                "response exceeds the one MiB limit".into(),
            ));
        }
        let mut bytes = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| NukiError::Request)?;
            if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
                return Err(NukiError::InvalidResponse(
                    "response exceeds the one MiB limit".into(),
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&bytes)
            .map_err(|_| NukiError::InvalidResponse("response is not valid JSON".into()))
    }
}

fn bridge_identity(info: &Value) -> Option<String> {
    info.pointer("/ids/hardwareId")
        .or_else(|| info.pointer("/ids/serverId"))
        .and_then(|value| {
            value
                .as_u64()
                .map(|value| value.to_string())
                .or_else(|| value.as_str().map(str::to_owned))
        })
        .filter(|value| !value.is_empty())
}

#[derive(Debug, Deserialize)]
pub(super) struct OperationResult {
    pub(super) success: bool,
    pub(super) message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    fn config(host: String) -> NukiBridgeConfig {
        NukiBridgeConfig {
            id: "hall".into(),
            name: "Hall bridge".into(),
            host,
            token: "token123".into(),
            callback_url: String::new(),
            callback_secret: String::new(),
        }
    }

    async fn fixture_server(
        responses: Vec<(&'static str, &'static str)>,
    ) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut requests = Vec::new();
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut request = vec![0_u8; 4096];
                let read = stream.read(&mut request).await.unwrap();
                requests.push(String::from_utf8_lossy(&request[..read]).into_owned());
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
            requests
        });
        (format!("http://{address}"), server)
    }

    #[test]
    fn bridge_identity_prefers_hardware_id_and_accepts_server_fallback() {
        assert_eq!(
            bridge_identity(&serde_json::json!({"ids":{"hardwareId":123,"serverId":456}})),
            Some("123".into())
        );
        assert_eq!(
            bridge_identity(&serde_json::json!({"ids":{"serverId":"bridge-456"}})),
            Some("bridge-456".into())
        );
    }

    #[test]
    fn request_errors_do_not_include_tokens() {
        assert_eq!(NukiError::Request.to_string(), "Nuki bridge request failed");
        assert!(!NukiError::Authentication.to_string().contains("token123"));
    }

    #[tokio::test]
    async fn inventory_retains_offline_devices_and_isolates_malformed_entries() {
        let (host, server) = fixture_server(vec![
            (
                "200 OK",
                r#"{"bridgeType":1,"ids":{"hardwareId":123},"versions":{"firmwareVersion":"1.13.0"},"serverConnected":true}"#,
            ),
            (
                "200 OK",
                r#"[{"deviceType":4,"nukiId":10,"name":"Front","lastKnownState":{"state":1,"stateName":"locked"}},{"deviceType":2,"nukiId":11,"name":"Opener"},{"deviceType":4,"name":"Broken"}]"#,
            ),
        ])
        .await;
        let inventory = Client::new(&config(host), 5)
            .unwrap()
            .inventory()
            .await
            .unwrap();
        let requests = server.await.unwrap();
        assert_eq!(inventory.identity, "123");
        assert_eq!(inventory.devices.len(), 2);
        assert_eq!(inventory.skipped_devices, 1);
        assert!(
            inventory
                .devices
                .iter()
                .any(|device| device.state.is_none())
        );
        assert!(requests[0].starts_with("GET /info?token=token123 "));
        assert!(requests[1].starts_with("GET /list?token=token123 "));
    }

    #[tokio::test]
    async fn command_waits_then_reads_back_confirmed_state() {
        let (host, server) = fixture_server(vec![
            ("200 OK", r#"{"success":true,"batteryCritical":false}"#),
            (
                "200 OK",
                r#"{"success":true,"state":3,"stateName":"unlocked","batteryCritical":false}"#,
            ),
        ])
        .await;
        let client = Client::new(&config(host), 5).unwrap();
        let device = DeviceSnapshot::from_value(
            "hall",
            "123",
            serde_json::json!({"deviceType":4,"nukiId":10,"name":"Front","lastKnownState":{"state":1}}),
        )
        .unwrap();
        let state = client.command(&device, Command::Lock(false)).await.unwrap();
        let requests = server.await.unwrap();
        assert_eq!(state.state, Some(3));
        assert!(requests[0].contains("/lockAction?"));
        assert!(requests[0].contains("action=1"));
        assert!(requests[0].contains("nowait=0"));
        assert!(requests[1].contains("/lockState?"));
    }

    #[tokio::test]
    async fn command_rejects_unsuccessful_state_readback() {
        let (host, server) = fixture_server(vec![
            ("200 OK", r#"{"success":true}"#),
            ("200 OK", r#"{"success":false}"#),
        ])
        .await;
        let client = Client::new(&config(host), 5).unwrap();
        let device = DeviceSnapshot::from_value(
            "hall",
            "123",
            serde_json::json!({"deviceType":4,"nukiId":10,"name":"Front"}),
        )
        .unwrap();

        let error = client
            .command(&device, Command::Lock(false))
            .await
            .unwrap_err();
        server.await.unwrap();

        assert!(matches!(error, NukiError::Rejected(_)));
    }

    #[tokio::test]
    async fn maps_authentication_rate_limit_and_malformed_json() {
        for (status, body, expected) in [
            ("401 Unauthorized", "{}", "authentication"),
            ("429 Too Many Requests", "{}", "rate"),
            ("200 OK", "not-json", "invalid"),
        ] {
            let (host, server) = fixture_server(vec![(status, body)]).await;
            let error = Client::new(&config(host), 5)
                .unwrap()
                .inventory()
                .await
                .unwrap_err();
            server.await.unwrap();
            match expected {
                "authentication" => assert!(matches!(error, NukiError::Authentication)),
                "rate" => assert!(matches!(error, NukiError::RateLimited)),
                _ => assert!(matches!(error, NukiError::InvalidResponse(_))),
            }
        }
    }
}
