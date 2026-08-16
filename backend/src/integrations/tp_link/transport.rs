use std::time::Duration;

mod discovery;
mod klap_crypto;

use md5::Md5;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sha2::Digest;
use thiserror::Error;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

use crate::{
    config::TpLinkDeviceConfig,
    domain::{CapabilityKind, CapabilityValue},
};

use super::mapping::{self, DeviceSnapshot};
use klap_crypto::{KlapSession, auth_hash, handshake_one_hash, handshake_two_hash};

const MAX_RESPONSE_BYTES: usize = 1_048_576;
const LEGACY_PORT: u16 = 9_999;

pub use discovery::discover;

#[derive(Debug, Error)]
pub enum TpLinkError {
    #[error("TP-Link credentials were rejected")]
    Authentication,
    #[error("TP-Link device returned HTTP {0}")]
    Http(StatusCode),
    #[error("TP-Link request failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("TP-Link HTTP request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("TP-Link returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("TP-Link command is not supported by this device")]
    UnsupportedCommand,
    #[error("TP-Link device identity does not match the configured hardware identity")]
    IdentityMismatch,
}

pub async fn poll(
    config: &TpLinkDeviceConfig,
    timeout_seconds: u64,
) -> Result<DeviceSnapshot, TpLinkError> {
    let snapshot = match config.protocol.as_str() {
        "legacy" => {
            let response = legacy_query(
                &config.host,
                timeout_seconds,
                &json!({"system":{"get_sysinfo":{}},"emeter":{"get_realtime":{}}}),
            )
            .await?;
            mapping::legacy_snapshot(config, &response)
        }
        "klap" | "klap_v2" => {
            let client = KlapClient::new(config, timeout_seconds)?;
            let info = client.query("get_device_info", None).await?;
            let energy = client.query("get_energy_usage", None).await.ok();
            mapping::smart_snapshot(config, &info, energy.as_ref())
        }
        _ => Err(TpLinkError::InvalidResponse(
            "unsupported configured protocol".into(),
        )),
    }?;
    verify_identity(config, &snapshot)?;
    Ok(snapshot)
}

fn verify_identity(
    config: &TpLinkDeviceConfig,
    snapshot: &DeviceSnapshot,
) -> Result<(), TpLinkError> {
    if config.hardware_id.is_empty()
        || snapshot.hardware_id.as_deref() == Some(config.hardware_id.as_str())
    {
        Ok(())
    } else {
        Err(TpLinkError::IdentityMismatch)
    }
}

pub async fn command(
    config: &TpLinkDeviceConfig,
    timeout_seconds: u64,
    kind: &CapabilityKind,
    capability_name: &str,
    value: &CapabilityValue,
) -> Result<(), TpLinkError> {
    let payload = mapping::command_payload(config, kind, capability_name, value)
        .ok_or(TpLinkError::UnsupportedCommand)?;
    match config.protocol.as_str() {
        "legacy" => {
            legacy_query(&config.host, timeout_seconds, &payload).await?;
        }
        "klap" | "klap_v2" => {
            let client = KlapClient::new(config, timeout_seconds)?;
            let params = payload
                .get("params")
                .cloned()
                .ok_or(TpLinkError::UnsupportedCommand)?;
            client.query("set_device_info", Some(params)).await?;
        }
        _ => return Err(TpLinkError::UnsupportedCommand),
    }
    Ok(())
}

async fn legacy_query(
    host: &str,
    timeout_seconds: u64,
    request: &Value,
) -> Result<Value, TpLinkError> {
    let operation = async {
        let mut stream = TcpStream::connect((host, LEGACY_PORT)).await?;
        stream.set_nodelay(true)?;
        let body = serde_json::to_vec(request)
            .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))?;
        stream.write_all(&xor_encrypt(&body, true)).await?;
        let length = stream.read_u32().await? as usize;
        if length > MAX_RESPONSE_BYTES {
            return Err(TpLinkError::InvalidResponse("payload too large".into()));
        }
        let mut encrypted = vec![0_u8; length];
        stream.read_exact(&mut encrypted).await?;
        let plain = xor_decrypt(&encrypted);
        serde_json::from_slice(&plain)
            .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))
    };
    timeout(Duration::from_secs(timeout_seconds), operation)
        .await
        .map_err(|_| TpLinkError::InvalidResponse("request timed out".into()))?
}

fn xor_encrypt(plain: &[u8], with_length: bool) -> Vec<u8> {
    let mut key = 171_u8;
    let mut output = Vec::with_capacity(plain.len() + usize::from(with_length) * 4);
    if with_length {
        output.extend_from_slice(&(plain.len() as u32).to_be_bytes());
    }
    for byte in plain {
        key ^= byte;
        output.push(key);
    }
    output
}

fn xor_decrypt(encrypted: &[u8]) -> Vec<u8> {
    let mut key = 171_u8;
    encrypted
        .iter()
        .map(|byte| {
            let plain = key ^ byte;
            key = *byte;
            plain
        })
        .collect()
}

struct KlapClient {
    http: reqwest::Client,
    root: String,
    username: String,
    password: String,
    version_two: bool,
}

impl KlapClient {
    fn new(config: &TpLinkDeviceConfig, timeout_seconds: u64) -> Result<Self, TpLinkError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .cookie_store(true)
            .build()?;
        Ok(Self {
            http,
            root: format!("http://{}/app", config.host),
            username: config.username.clone(),
            password: config.password.clone(),
            version_two: config.protocol == "klap_v2",
        })
    }

    async fn query(&self, method: &str, params: Option<Value>) -> Result<Value, TpLinkError> {
        let mut session = self.handshake().await?;
        let mut request = json!({
            "method": method,
            "request_time_milis": chrono::Utc::now().timestamp_millis(),
            "terminal_uuid": hex::encode(Md5::digest(uuid::Uuid::new_v4().as_bytes())),
        });
        if let Some(params) = params {
            request["params"] = params;
        }
        let plain = serde_json::to_vec(&request)
            .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))?;
        let (payload, sequence) = session.encrypt(&plain);
        let response = self
            .http
            .post(format!("{}/request", self.root))
            .query(&[("seq", sequence)])
            .body(payload)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(TpLinkError::Http(response.status()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(TpLinkError::InvalidResponse("payload too large".into()));
        }
        let plain = session.decrypt(&bytes)?;
        let response: Value = serde_json::from_slice(&plain)
            .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))?;
        if response
            .get("error_code")
            .and_then(Value::as_i64)
            .unwrap_or_default()
            != 0
        {
            return Err(TpLinkError::InvalidResponse(format!(
                "device returned error {}",
                response.get("error_code").unwrap_or(&Value::Null)
            )));
        }
        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    }

    async fn handshake(&self) -> Result<KlapSession, TpLinkError> {
        let local_seed = rand::random::<[u8; 16]>();
        let response = self
            .http
            .post(format!("{}/handshake1", self.root))
            .body(local_seed.to_vec())
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(TpLinkError::Http(response.status()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() != 48 {
            return Err(TpLinkError::InvalidResponse(
                "unexpected handshake response".into(),
            ));
        }
        let remote_seed: [u8; 16] = bytes[..16]
            .try_into()
            .map_err(|_| TpLinkError::InvalidResponse("invalid remote seed".into()))?;
        let auth_hash = auth_hash(&self.username, &self.password, self.version_two);
        let expected = handshake_one_hash(&local_seed, &remote_seed, &auth_hash, self.version_two);
        if bytes[16..] != expected {
            return Err(TpLinkError::Authentication);
        }
        let response = self
            .http
            .post(format!("{}/handshake2", self.root))
            .body(handshake_two_hash(
                &local_seed,
                &remote_seed,
                &auth_hash,
                self.version_two,
            ))
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(TpLinkError::Http(response.status()));
        }
        Ok(KlapSession::new(local_seed, remote_seed, auth_hash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_xor_round_trips_with_and_without_tcp_length() {
        let plain = br#"{"system":{"get_sysinfo":{}}}"#;
        let encrypted = xor_encrypt(plain, false);
        assert_eq!(xor_decrypt(&encrypted), plain);
        let tcp = xor_encrypt(plain, true);
        assert_eq!(
            u32::from_be_bytes(tcp[..4].try_into().unwrap()) as usize,
            plain.len()
        );
        assert_eq!(xor_decrypt(&tcp[4..]), plain);
    }

    #[test]
    fn configured_hardware_identity_rejects_a_reused_ip_address() {
        let config = TpLinkDeviceConfig {
            hardware_id: "expected".into(),
            ..TpLinkDeviceConfig::default()
        };
        let snapshot = DeviceSnapshot {
            hardware_id: Some("different".into()),
            name: "Different plug".into(),
            manufacturer: "TP-Link".into(),
            model: None,
            observations: vec![],
        };
        assert!(matches!(
            verify_identity(&config, &snapshot),
            Err(TpLinkError::IdentityMismatch)
        ));
    }
}
