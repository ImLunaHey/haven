use std::time::Duration;

use bytes::Bytes;
use reqwest::StatusCode;
use serde_json::{Value, json};
use thiserror::Error;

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
    username: String,
    password: String,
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
            username: config.username.clone(),
            password: config.password.clone(),
        })
    }

    pub async fn poll(&self, configured_name: &str) -> Result<HostSnapshot, ReolinkError> {
        let token = self.login().await?;
        let host = self
            .batch(
                &token,
                vec![
                    json!({"cmd":"GetChannelstatus","action":0,"param":{}}),
                    json!({"cmd":"GetDevInfo","action":0,"param":{}}),
                ],
            )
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
                self.batch(
                    &token,
                    vec![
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
                    ],
                )
                .await?,
            ));
        }
        mapping::snapshot(configured_name, &host, &states)
    }

    pub async fn snapshot(&self, channel: u8) -> Result<Bytes, ReolinkError> {
        let token = self.login().await?;
        let channel = channel.to_string();
        let response = self
            .http
            .get(&self.root)
            .query(&[
                ("cmd", "Snap"),
                ("channel", channel.as_str()),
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
        let token = self.login().await?;
        self.set_with_token(&token, command).await
    }

    pub async fn set_capability(
        &self,
        channel: u8,
        kind: &CapabilityKind,
        name: &str,
        value: &CapabilityValue,
        options: &[String],
    ) -> Result<(), ReolinkError> {
        let token = self.login().await?;
        let command =
            if kind == &CapabilityKind::ButtonEvent && name.eq_ignore_ascii_case("PTZ preset") {
                let preset = match value {
                    CapabilityValue::Text(value) => value,
                    _ => return Err(ReolinkError::UnsupportedCommand),
                };
                let response = self
                    .batch(
                        &token,
                        vec![json!({"cmd":"GetPtzPreset","action":0,"param":{"channel":channel}})],
                    )
                    .await?;
                mapping::ptz_command(channel, &response, preset)
            } else {
                mapping::command(channel, kind, name, value, options)
            }
            .ok_or(ReolinkError::UnsupportedCommand)?;
        self.set_with_token(&token, command).await
    }

    async fn set_with_token(&self, token: &str, command: Value) -> Result<(), ReolinkError> {
        let response = self.batch(token, vec![command]).await?;
        let result = response
            .first()
            .ok_or_else(|| ReolinkError::InvalidResponse("missing command response".into()))?;
        if result.get("code").and_then(Value::as_i64).unwrap_or(1) != 0 {
            return Err(ReolinkError::UnsupportedCommand);
        }
        Ok(())
    }

    async fn login(&self) -> Result<String, ReolinkError> {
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
        value
            .pointer("/0/value/Token/name")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .map(str::to_owned)
            .ok_or(ReolinkError::Authentication)
    }

    async fn batch(&self, token: &str, body: Vec<Value>) -> Result<Vec<Value>, ReolinkError> {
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
}
