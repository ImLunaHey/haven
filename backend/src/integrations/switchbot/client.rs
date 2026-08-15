use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, Mac};
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::Sha256;
use thiserror::Error;
use uuid::Uuid;

use crate::config::SwitchBotConfig;

use super::mapping::DeviceSnapshot;

const API: &str = "https://api.switch-bot.com/v1.1";

#[derive(Debug, Error)]
pub enum SwitchBotError {
    #[error("SwitchBot authentication failed")]
    Authentication,
    #[error("SwitchBot request was rate limited")]
    RateLimited,
    #[error("SwitchBot device is offline")]
    Offline,
    #[error("SwitchBot does not support that command")]
    UnsupportedCommand,
    #[error("SwitchBot returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("SwitchBot request failed: {0}")]
    Request(#[from] reqwest::Error),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    status_code: u16,
    #[serde(default)]
    message: String,
    #[serde(default)]
    body: Value,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, SwitchBotError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .build()?,
            base_url: API.into(),
        })
    }

    #[cfg(test)]
    fn with_base_url(base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
        }
    }

    pub async fn devices(
        &self,
        config: &SwitchBotConfig,
    ) -> Result<Vec<DeviceSnapshot>, SwitchBotError> {
        let body = self.request(config, Method::GET, "devices", None).await?;
        let devices = body
            .get("deviceList")
            .and_then(Value::as_array)
            .ok_or_else(|| SwitchBotError::InvalidResponse("missing deviceList".into()))?;
        let mut snapshots = Vec::new();
        for device in devices {
            let Some(snapshot) = DeviceSnapshot::from_inventory(device) else {
                continue;
            };
            match self
                .request(
                    config,
                    Method::GET,
                    &format!("devices/{}/status", snapshot.id),
                    None,
                )
                .await
            {
                Ok(status) => snapshots.push(snapshot.with_status(status, true)),
                Err(SwitchBotError::Offline) => {
                    snapshots.push(snapshot.with_status(Value::Null, false));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(snapshots)
    }

    pub async fn send_command(
        &self,
        config: &SwitchBotConfig,
        device_id: &str,
        command: &str,
        parameter: Value,
    ) -> Result<(), SwitchBotError> {
        self.request(
            config,
            Method::POST,
            &format!("devices/{device_id}/commands"),
            Some(json!({
                "commandType": "command",
                "command": command,
                "parameter": parameter,
            })),
        )
        .await?;
        Ok(())
    }

    async fn request(
        &self,
        config: &SwitchBotConfig,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, SwitchBotError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| SwitchBotError::InvalidResponse("system clock is before epoch".into()))?
            .as_millis();
        let nonce = Uuid::new_v4().to_string();
        let signature = signature(&config.token, &config.secret, timestamp, &nonce)?;
        let mut request = self
            .http
            .request(method, format!("{}/{path}", self.base_url))
            .header("Authorization", &config.token)
            .header("t", timestamp.to_string())
            .header("nonce", nonce)
            .header("sign", signature)
            .header("Content-Type", "application/json; charset=utf8");
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await?;
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(SwitchBotError::Authentication);
            }
            StatusCode::TOO_MANY_REQUESTS => return Err(SwitchBotError::RateLimited),
            status if status.is_server_error() => {
                return Err(SwitchBotError::InvalidResponse(format!(
                    "provider HTTP status {status}"
                )));
            }
            _ => {}
        }
        let envelope: Envelope = response.json().await?;
        match envelope.status_code {
            100 => Ok(envelope.body),
            161 | 171 => Err(SwitchBotError::Offline),
            190 => Err(SwitchBotError::Authentication),
            429 => Err(SwitchBotError::RateLimited),
            code => Err(SwitchBotError::InvalidResponse(format!(
                "provider status {code}: {}",
                envelope.message
            ))),
        }
    }
}

fn signature(
    token: &str,
    secret: &str,
    timestamp: u128,
    nonce: &str,
) -> Result<String, SwitchBotError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|_| SwitchBotError::InvalidResponse("invalid signing secret".into()))?;
    mac.update(format!("{token}{timestamp}{nonce}").as_bytes());
    Ok(STANDARD.encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_matches_the_vendor_v11_contract() {
        assert_eq!(
            signature("token", "secret", 1_690_000_000_000, "nonce").unwrap(),
            "QQQQHTrMYUQ5Cnz8X+thLhn513K5OMfgDTgKNgscNIs="
        );
    }

    #[test]
    fn test_client_can_target_a_fixture_server_without_changing_production_api() {
        let client = Client::with_base_url("http://127.0.0.1:1234/v1.1".into());
        assert_eq!(client.base_url, "http://127.0.0.1:1234/v1.1");
        assert_eq!(API, "https://api.switch-bot.com/v1.1");
    }
}
