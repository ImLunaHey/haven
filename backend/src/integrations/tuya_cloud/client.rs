use std::{sync::Arc, time::Duration};

use hmac::{Hmac, Mac};
use reqwest::{Method, StatusCode, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    config::TuyaCloudConfig,
    domain::{CapabilityKind, CapabilityValue},
};

use super::mapping;

const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;
const MAX_DEVICES: usize = 500;

#[derive(Debug, Error)]
pub enum TuyaCloudError {
    #[error("Tuya cloud credentials were rejected")]
    Authentication,
    #[error("Tuya cloud access is missing a required permission")]
    Forbidden,
    #[error("Tuya cloud rate limit was reached")]
    RateLimited,
    #[error("Tuya cloud returned HTTP {0}")]
    Http(StatusCode),
    #[error("Tuya cloud request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Tuya cloud returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Tuya cloud rejected the request ({code}): {message}")]
    Provider { code: String, message: String },
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    root: Url,
    access_id: String,
    access_secret: String,
    user_id: String,
    token: Arc<RwLock<Option<Token>>>,
}

#[derive(Debug, Clone)]
struct Token {
    value: String,
    expires_at_ms: i64,
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub device: Device,
    pub specification: Specification,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub category: String,
    pub product_id: Option<String>,
    pub product_name: Option<String>,
    pub online: bool,
    #[serde(default)]
    pub status: Vec<Status>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Status {
    pub code: String,
    pub value: Value,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Specification {
    #[serde(default)]
    pub functions: Vec<SpecificationItem>,
    #[serde(default)]
    pub status: Vec<SpecificationItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpecificationItem {
    pub code: String,
    #[serde(rename = "type")]
    pub value_type: String,
    #[serde(default)]
    pub values: String,
}

#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    success: bool,
    result: Option<T>,
    code: Option<Value>,
    msg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenResult {
    access_token: String,
    expire_time: i64,
}

#[derive(Debug, Serialize)]
struct Commands<'a> {
    commands: [CommandPayload<'a>; 1],
}

#[derive(Debug, Serialize)]
struct CommandPayload<'a> {
    code: &'a str,
    value: &'a Value,
}

impl Client {
    pub fn new(config: &TuyaCloudConfig) -> Result<Self, TuyaCloudError> {
        let root = config
            .endpoint()
            .ok_or_else(|| TuyaCloudError::InvalidResponse("unsupported region".into()))?;
        Self::with_root(config, root)
    }

    fn with_root(config: &TuyaCloudConfig, root: &str) -> Result<Self, TuyaCloudError> {
        let root =
            Url::parse(root).map_err(|error| TuyaCloudError::InvalidResponse(error.to_string()))?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            http,
            root,
            access_id: config.access_id.trim().into(),
            access_secret: config.access_secret.trim().into(),
            user_id: config.user_id.trim().into(),
            token: Arc::new(RwLock::new(None)),
        })
    }

    pub async fn devices(&self) -> Result<Vec<DeviceSnapshot>, TuyaCloudError> {
        let user_id = encode_path_segment(&self.user_id);
        let devices: Vec<Device> = self.get(&format!("v1.0/users/{user_id}/devices")).await?;
        if devices.len() > MAX_DEVICES {
            return Err(TuyaCloudError::InvalidResponse(format!(
                "device inventory exceeded {MAX_DEVICES} entries"
            )));
        }
        let mut output = Vec::with_capacity(devices.len());
        for device in devices {
            let id = encode_path_segment(&device.id);
            let specification = self
                .get(&format!("v1.0/iot-03/devices/{id}/specification"))
                .await
                .unwrap_or_default();
            output.push(DeviceSnapshot {
                device,
                specification,
            });
        }
        Ok(output)
    }

    pub async fn command(
        &self,
        device_id: &str,
        kind: &CapabilityKind,
        capability_name: &str,
        value: &CapabilityValue,
    ) -> Result<(), TuyaCloudError> {
        let id = encode_path_segment(device_id);
        let specification: Specification = self
            .get(&format!("v1.0/iot-03/devices/{id}/specification"))
            .await?;
        let (code, value) = mapping::command(&specification, kind, capability_name, value)
            .ok_or_else(|| TuyaCloudError::InvalidResponse("unsupported command".into()))?;
        let body = Commands {
            commands: [CommandPayload {
                code: &code,
                value: &value,
            }],
        };
        let _: bool = self
            .request(
                Method::POST,
                &format!("v1.0/iot-03/devices/{id}/commands"),
                Some(&body),
            )
            .await?;
        Ok(())
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, TuyaCloudError> {
        self.request::<T, ()>(Method::GET, path, None).await
    }

    async fn request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, TuyaCloudError> {
        let token = self.access_token().await?;
        self.signed_request(method, path, body, Some(&token)).await
    }

    async fn access_token(&self) -> Result<String, TuyaCloudError> {
        let now = chrono::Utc::now().timestamp_millis();
        if let Some(token) = self.token.read().await.as_ref()
            && token.expires_at_ms - 60_000 > now
        {
            return Ok(token.value.clone());
        }
        let result: TokenResult = self
            .signed_request::<TokenResult, ()>(Method::GET, "v1.0/token?grant_type=1", None, None)
            .await?;
        let token = Token {
            value: result.access_token,
            expires_at_ms: now + result.expire_time.saturating_mul(1_000),
        };
        let value = token.value.clone();
        *self.token.write().await = Some(token);
        Ok(value)
    }

    async fn signed_request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
        access_token: Option<&str>,
    ) -> Result<T, TuyaCloudError> {
        let body = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|error| TuyaCloudError::InvalidResponse(error.to_string()))?
            .unwrap_or_default();
        let timestamp = chrono::Utc::now().timestamp_millis().to_string();
        let nonce = Uuid::new_v4().simple().to_string();
        let signature = sign(
            &self.access_id,
            &self.access_secret,
            access_token,
            &timestamp,
            &nonce,
            method.as_str(),
            path,
            &body,
        );
        let url = self
            .root
            .join(path)
            .map_err(|error| TuyaCloudError::InvalidResponse(error.to_string()))?;
        if url.scheme() != self.root.scheme() || url.host_str() != self.root.host_str() {
            return Err(TuyaCloudError::InvalidResponse(
                "request URL changed provider origin".into(),
            ));
        }
        let mut request = self
            .http
            .request(method, url)
            .header("client_id", &self.access_id)
            .header("sign", signature)
            .header("t", timestamp)
            .header("sign_method", "HMAC-SHA256")
            .header("nonce", nonce);
        if let Some(access_token) = access_token {
            request = request.header("access_token", access_token);
        }
        if !body.is_empty() {
            request = request
                .header("content-type", "application/json")
                .body(body);
        }
        let response = request.send().await?;
        match response.status() {
            StatusCode::UNAUTHORIZED => return Err(TuyaCloudError::Authentication),
            StatusCode::FORBIDDEN => return Err(TuyaCloudError::Forbidden),
            StatusCode::TOO_MANY_REQUESTS => return Err(TuyaCloudError::RateLimited),
            status if !status.is_success() => return Err(TuyaCloudError::Http(status)),
            _ => {}
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
        {
            return Err(TuyaCloudError::InvalidResponse("payload too large".into()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(TuyaCloudError::InvalidResponse("payload too large".into()));
        }
        let response: ApiResponse<T> = serde_json::from_slice(&bytes)
            .map_err(|error| TuyaCloudError::InvalidResponse(error.to_string()))?;
        if !response.success {
            let code = response
                .code
                .map_or_else(|| "unknown".into(), |value| value.to_string());
            return Err(TuyaCloudError::Provider {
                code,
                message: response.msg.unwrap_or_else(|| "unknown error".into()),
            });
        }
        response
            .result
            .ok_or_else(|| TuyaCloudError::InvalidResponse("missing result".into()))
    }
}

#[allow(clippy::too_many_arguments)]
fn sign(
    access_id: &str,
    access_secret: &str,
    access_token: Option<&str>,
    timestamp: &str,
    nonce: &str,
    method: &str,
    path: &str,
    body: &[u8],
) -> String {
    let content_hash = hex::encode(Sha256::digest(body));
    let string_to_sign = format!("{method}\n{content_hash}\n\n/{path}");
    let payload = format!(
        "{access_id}{}{timestamp}{nonce}{string_to_sign}",
        access_token.unwrap_or_default()
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(access_secret.as_bytes())
        .expect("HMAC accepts keys of any length");
    mac.update(payload.as_bytes());
    hex::encode_upper(mac.finalize().into_bytes())
}

fn encode_path_segment(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_cover_token_time_nonce_method_path_and_body() {
        let signature = sign(
            "client",
            "secret",
            Some("token"),
            "1700000000000",
            "nonce",
            "POST",
            "v1.0/iot-03/devices/device/commands",
            br#"{"commands":[]}"#,
        );
        assert_eq!(signature.len(), 64);
        assert_eq!(
            signature,
            sign(
                "client",
                "secret",
                Some("token"),
                "1700000000000",
                "nonce",
                "POST",
                "v1.0/iot-03/devices/device/commands",
                br#"{"commands":[]}"#
            )
        );
        assert_ne!(
            signature,
            sign(
                "client",
                "secret",
                Some("token"),
                "1700000000001",
                "nonce",
                "POST",
                "v1.0/iot-03/devices/device/commands",
                br#"{"commands":[]}"#
            )
        );
    }
}
