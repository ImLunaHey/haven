use std::time::{Duration, Instant};

use bytes::Bytes;
use reqwest::StatusCode;
use serde_json::{Value, json};
use thiserror::Error;
use tokio::sync::Mutex;

use crate::{
    config::ReolinkHostConfig,
    domain::{CapabilityKind, CapabilityValue},
};

use super::mapping::{self, HostSnapshot};

const MAX_JSON_BYTES: usize = 2 * 1_048_576;
const MAX_SNAPSHOT_BYTES: usize = 20 * 1_048_576;

#[derive(Debug, Error)]
pub enum ReolinkError {
    #[error("Reolink credentials were rejected")]
    Authentication,
    #[error("Reolink device returned HTTP {0}")]
    Http(StatusCode),
    #[error("Reolink request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Reolink returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Reolink command is not supported")]
    UnsupportedCommand,
}

pub struct Client {
    http: reqwest::Client,
    root: String,
    host: String,
    username: String,
    password: String,
    session: Mutex<Option<Session>>,
}

#[derive(Debug, Clone)]
struct Session {
    token: String,
    expires_at: Instant,
}

impl Client {
    pub fn new(config: &ReolinkHostConfig, timeout_seconds: u64) -> Result<Self, ReolinkError> {
        let scheme = if config.use_https { "https" } else { "http" };
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .danger_accept_invalid_certs(!config.verify_tls)
                .build()?,
            root: format!("{scheme}://{}:{}/cgi-bin/api.cgi", config.host, config.port),
            host: config.host.clone(),
            username: config.username.clone(),
            password: config.password.clone(),
            session: Mutex::new(None),
        })
    }

    pub async fn poll(&self, configured_name: &str) -> Result<HostSnapshot, ReolinkError> {
        let host = self
            .batch(vec![
                json!({"cmd":"GetChannelstatus","action":0,"param":{}}),
                json!({"cmd":"GetDevInfo","action":0,"param":{}}),
            ])
            .await?;
        let channels = mapping::channel_descriptors(&host);
        let mut states = Vec::with_capacity(channels.len());
        for descriptor in &channels {
            if !descriptor.online {
                continue;
            }
            let channel = descriptor.channel;
            states.push((
                channel,
                self.batch(vec![
                    json!({"cmd":"GetMdState","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetAiState","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetEvents","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetBatteryInfo","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetWhiteLed","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetAudioAlarmV20","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetPtzPreset","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetRtspUrl","action":0,"param":{"channel":channel}}),
                    json!({"cmd":"GetRecV20","action":1,"param":{"channel":channel}}),
                    json!({"cmd":"GetRec","action":1,"param":{"channel":channel}}),
                ])
                .await
                .unwrap_or_default(),
            ));
        }
        let mut snapshot = mapping::snapshot(configured_name, &host, &states)?;
        for channel in &mut snapshot.channels {
            channel.stream_url = channel
                .stream_url
                .take()
                .and_then(|url| self.private_stream_url(&url));
        }
        Ok(snapshot)
    }

    pub async fn snapshot(&self, channel: u8) -> Result<Bytes, ReolinkError> {
        self.snapshot_attempt(channel, false).await
    }

    async fn snapshot_attempt(&self, channel: u8, retried: bool) -> Result<Bytes, ReolinkError> {
        let token = self.token().await?;
        let channel_query = channel.to_string();
        let response = self
            .http
            .get(&self.root)
            .query(&[
                ("cmd", "Snap"),
                ("channel", channel_query.as_str()),
                ("snapType", "sub"),
                ("token", token.as_str()),
            ])
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(ReolinkError::Http(response.status()));
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        if !content_type.starts_with("image/") {
            self.invalidate_session(&token).await;
            if !retried {
                return Box::pin(self.snapshot_attempt(channel, true)).await;
            }
            return Err(ReolinkError::Authentication);
        }
        let bytes = response.bytes().await?;
        if bytes.is_empty() || bytes.len() > MAX_SNAPSHOT_BYTES {
            return Err(ReolinkError::InvalidResponse(
                "invalid snapshot size".into(),
            ));
        }
        Ok(bytes)
    }

    pub async fn set(&self, command: Value) -> Result<(), ReolinkError> {
        let response = self.batch(vec![command]).await?;
        let result = response
            .first()
            .ok_or_else(|| ReolinkError::InvalidResponse("missing command response".into()))?;
        if result.get("code").and_then(Value::as_i64).unwrap_or(1) != 0 {
            return Err(ReolinkError::UnsupportedCommand);
        }
        Ok(())
    }

    pub async fn set_capability(
        &self,
        channel: u8,
        kind: &CapabilityKind,
        name: &str,
        value: &CapabilityValue,
        options: &[String],
    ) -> Result<(), ReolinkError> {
        let command =
            if kind == &CapabilityKind::ButtonEvent && name.eq_ignore_ascii_case("PTZ preset") {
                let preset = match value {
                    CapabilityValue::Text(value) => value,
                    _ => return Err(ReolinkError::UnsupportedCommand),
                };
                let response = self
                    .batch(vec![
                        json!({"cmd":"GetPtzPreset","action":0,"param":{"channel":channel}}),
                    ])
                    .await?;
                mapping::ptz_command(channel, &response, preset)
            } else {
                mapping::command(channel, kind, name, value, options)
            }
            .ok_or(ReolinkError::UnsupportedCommand)?;
        self.set(command).await
    }

    async fn token(&self) -> Result<String, ReolinkError> {
        let mut session = self.session.lock().await;
        if let Some(current) = session.as_ref()
            && current.expires_at > Instant::now() + Duration::from_secs(300)
        {
            return Ok(current.token.clone());
        }
        if let Some(current) = session.take() {
            self.logout(&current.token).await;
        }
        let fresh = self.login().await?;
        let token = fresh.token.clone();
        *session = Some(fresh);
        Ok(token)
    }

    async fn login(&self) -> Result<Session, ReolinkError> {
        let body = vec![
            json!({"cmd":"Login","action":0,"param":{"User":{"userName":self.username,"password":self.password}}}),
        ];
        let response = self
            .http
            .post(&self.root)
            .query(&[("cmd", "Login"), ("token", "null")])
            .json(&body)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(ReolinkError::Http(response.status()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_JSON_BYTES {
            return Err(ReolinkError::InvalidResponse(
                "login payload too large".into(),
            ));
        }
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|error| ReolinkError::InvalidResponse(error.to_string()))?;
        let token = value
            .pointer("/0/value/Token/name")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .map(str::to_owned)
            .ok_or(ReolinkError::Authentication)?;
        let lease_seconds = value
            .pointer("/0/value/Token/leaseTime")
            .and_then(Value::as_u64)
            .unwrap_or(3_600)
            .clamp(60, 86_400);
        Ok(Session {
            token,
            expires_at: Instant::now() + Duration::from_secs(lease_seconds),
        })
    }

    async fn logout(&self, token: &str) {
        let _ = self
            .batch_once(token, vec![json!({"cmd":"Logout","action":0,"param":{}})])
            .await;
    }

    async fn invalidate_session(&self, token: &str) {
        let mut session = self.session.lock().await;
        if session.as_ref().is_some_and(|value| value.token == token) {
            *session = None;
        }
    }

    pub(super) async fn batch(&self, body: Vec<Value>) -> Result<Vec<Value>, ReolinkError> {
        let token = self.token().await?;
        let response = self.batch_once(&token, body.clone()).await?;
        if !authentication_failed(&response) {
            return Ok(response);
        }
        self.invalidate_session(&token).await;
        let token = self.token().await?;
        let response = self.batch_once(&token, body).await?;
        if authentication_failed(&response) {
            self.invalidate_session(&token).await;
            return Err(ReolinkError::Authentication);
        }
        Ok(response)
    }

    pub(super) async fn authenticated_get(
        &self,
        params: &[(&str, String)],
    ) -> Result<reqwest::Response, ReolinkError> {
        for attempt in 0..2 {
            let token = self.token().await?;
            let response = self
                .http
                .get(&self.root)
                .query(params)
                .query(&[("token", token.as_str())])
                .send()
                .await?;
            if !response.status().is_success() {
                return Err(ReolinkError::Http(response.status()));
            }
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("");
            if !content_type.contains("json") {
                return Ok(response);
            }
            self.invalidate_session(&token).await;
            if attempt == 1 {
                return Err(ReolinkError::Authentication);
            }
        }
        Err(ReolinkError::Authentication)
    }

    async fn batch_once(&self, token: &str, body: Vec<Value>) -> Result<Vec<Value>, ReolinkError> {
        let cmd = body
            .first()
            .and_then(|item| item.get("cmd"))
            .and_then(Value::as_str)
            .unwrap_or("GetDevInfo");
        let response = self
            .http
            .post(&self.root)
            .query(&[("cmd", cmd), ("token", token)])
            .json(&body)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(ReolinkError::Http(response.status()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_JSON_BYTES {
            return Err(ReolinkError::InvalidResponse(
                "response payload too large".into(),
            ));
        }
        serde_json::from_slice(&bytes)
            .map_err(|error| ReolinkError::InvalidResponse(error.to_string()))
    }

    fn private_stream_url(&self, value: &str) -> Option<String> {
        let mut url = reqwest::Url::parse(value).ok()?;
        if !matches!(url.scheme(), "rtsp" | "rtsps") || url.host_str() != Some(self.host.as_str()) {
            return None;
        }
        url.set_username("").ok()?;
        url.set_password(None).ok()?;
        Some(url.into())
    }
}

fn authentication_failed(response: &[Value]) -> bool {
    response.iter().any(|item| {
        item.pointer("/error/rspCode").and_then(Value::as_i64) == Some(-6)
            || item
                .pointer("/error/detail")
                .and_then(Value::as_str)
                .is_some_and(|detail| detail.to_ascii_lowercase().contains("login"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client() -> Client {
        Client::new(
            &ReolinkHostConfig {
                host: "camera.local".into(),
                port: 80,
                username: "haven".into(),
                password: "private".into(),
                ..ReolinkHostConfig::default()
            },
            2,
        )
        .expect("client")
    }

    #[test]
    fn accepts_only_origin_locked_rtsp_urls_and_strips_credentials() {
        assert_eq!(
            client().private_stream_url("rtsp://admin:secret@camera.local:554/live"),
            Some("rtsp://camera.local:554/live".into())
        );
        assert!(
            client()
                .private_stream_url("rtsp://10.0.0.99/live")
                .is_none()
        );
        assert!(
            client()
                .private_stream_url("https://camera.local/live")
                .is_none()
        );
    }

    #[test]
    fn identifies_expired_session_responses() {
        assert!(authentication_failed(&[
            json!({"code":1,"error":{"rspCode":-6,"detail":"please login first"}})
        ]));
        assert!(!authentication_failed(&[
            json!({"cmd":"GetDevInfo","code":0,"value":{}})
        ]));
    }
}
