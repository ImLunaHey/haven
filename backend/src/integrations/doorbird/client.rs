use std::time::Duration;

use reqwest::{Response, StatusCode, header};
use serde::Deserialize;
use serde_json::Value;
use thiserror::Error;

use crate::config::DoorBirdDeviceConfig;

use super::mapping::DeviceSnapshot;

#[derive(Debug, Error)]
pub enum DoorBirdError {
    #[error("DoorBird authentication failed")]
    Authentication,
    #[error(
        "DoorBird rejected talkback because audio is not currently permitted or another client is speaking"
    )]
    TalkbackUnavailable,
    #[error("DoorBird returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("DoorBird request failed: {0}")]
    Request(#[from] reqwest::Error),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "BHA")]
    bha: Bha,
}

#[derive(Deserialize)]
struct Bha {
    #[serde(rename = "RETURNCODE")]
    return_code: String,
    #[serde(rename = "VERSION", default)]
    version: Vec<Value>,
}

impl Client {
    pub fn new(config: &DoorBirdDeviceConfig, timeout_seconds: u64) -> Result<Self, DoorBirdError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .danger_accept_invalid_certs(!config.verify_tls)
                .build()?,
            base_url: config.host.trim().trim_end_matches('/').into(),
            username: config.username.clone(),
            password: config.password.clone(),
        })
    }

    #[cfg(test)]
    fn with_base_url(base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
            username: "user".into(),
            password: "pass".into(),
        }
    }

    pub async fn info(&self, config_id: &str, name: &str) -> Result<DeviceSnapshot, DoorBirdError> {
        let response = self.get("info.cgi").send().await?;
        let envelope: Envelope = self.checked(response).await?.json().await?;
        if envelope.bha.return_code != "1" {
            return Err(DoorBirdError::InvalidResponse(format!(
                "provider return code {}",
                envelope.bha.return_code
            )));
        }
        let value = envelope
            .bha
            .version
            .into_iter()
            .next()
            .ok_or_else(|| DoorBirdError::InvalidResponse("missing device version".into()))?;
        DeviceSnapshot::from_info(config_id, name, &self.base_url, value)
    }

    pub async fn snapshot(&self) -> Result<Vec<u8>, DoorBirdError> {
        let response = self.get("image.cgi").send().await?;
        Ok(self.checked(response).await?.bytes().await?.to_vec())
    }

    pub async fn energize_relay(&self, relay: &str) -> Result<(), DoorBirdError> {
        let response = self
            .get("open-door.cgi")
            .query(&[("r", relay)])
            .send()
            .await?;
        let envelope: Envelope = self.checked(response).await?.json().await?;
        if envelope.bha.return_code != "1" {
            return Err(DoorBirdError::InvalidResponse(format!(
                "relay return code {}",
                envelope.bha.return_code
            )));
        }
        Ok(())
    }

    pub async fn transmit_audio(&self, audio: Vec<u8>) -> Result<(), DoorBirdError> {
        let response = self
            .post("audio-transmit.cgi")
            .header(header::CONTENT_TYPE, "audio/basic")
            .body(audio)
            .send()
            .await?;
        match response.status() {
            StatusCode::BAD_REQUEST
            | StatusCode::CONFLICT
            | StatusCode::LOCKED
            | StatusCode::SERVICE_UNAVAILABLE => Err(DoorBirdError::TalkbackUnavailable),
            _ => {
                self.checked(response).await?;
                Ok(())
            }
        }
    }

    pub async fn monitor(&self) -> Result<Response, DoorBirdError> {
        let response = self
            .get("monitor.cgi")
            .query(&[("ring", "doorbell,motionsensor")])
            .timeout(Duration::from_secs(45))
            .send()
            .await?;
        self.checked(response).await
    }

    fn get(&self, endpoint: &str) -> reqwest::RequestBuilder {
        self.http
            .get(self.url(endpoint))
            .basic_auth(&self.username, Some(&self.password))
    }
    fn post(&self, endpoint: &str) -> reqwest::RequestBuilder {
        self.http
            .post(self.url(endpoint))
            .basic_auth(&self.username, Some(&self.password))
    }
    fn url(&self, endpoint: &str) -> String {
        format!("{}/bha-api/{endpoint}", self.base_url)
    }

    async fn checked(&self, response: Response) -> Result<Response, DoorBirdError> {
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(DoorBirdError::Authentication),
            status if !status.is_success() => Err(DoorBirdError::InvalidResponse(format!(
                "device HTTP status {status}"
            ))),
            _ => Ok(response),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn client_targets_the_published_lan_api_without_embedding_credentials() {
        let client = Client::with_base_url("http://doorbird.local".into());
        assert_eq!(
            client.url("info.cgi"),
            "http://doorbird.local/bha-api/info.cgi"
        );
        assert!(!client.url("info.cgi").contains("user"));
    }
}
