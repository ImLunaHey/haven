use std::time::Duration;

use reqwest::{StatusCode, header};
use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;

use crate::config::TahomaConfig;

use super::mapping::DeviceSnapshot;

const API_PATH: &str = "enduser-mobile-web/1/enduserAPI";

#[derive(Debug, Error)]
pub enum TahomaError {
    #[error("TaHoma authentication failed")]
    Authentication,
    #[error("TaHoma gateway was rate limited")]
    RateLimited,
    #[error("TaHoma event listener expired")]
    ListenerExpired,
    #[error("TaHoma returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("TaHoma request failed: {0}")]
    Request(#[from] reqwest::Error),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
}

#[derive(Deserialize)]
struct Setup {
    #[serde(default)]
    devices: Vec<DeviceSnapshot>,
}

#[derive(Deserialize)]
struct Listener {
    id: String,
}

impl Client {
    pub fn new(config: &TahomaConfig) -> Result<Self, TahomaError> {
        let mut headers = header::HeaderMap::new();
        let authorization = header::HeaderValue::from_str(&format!("Bearer {}", config.token))
            .map_err(|_| TahomaError::InvalidResponse("invalid developer token".into()))?;
        headers.insert(header::AUTHORIZATION, authorization);
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(config.timeout_seconds))
                .danger_accept_invalid_certs(!config.verify_tls)
                .default_headers(headers)
                .build()?,
            base_url: format!("{}/{API_PATH}", config.host.trim().trim_end_matches('/')),
        })
    }

    #[cfg(test)]
    fn with_base_url(base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
        }
    }

    pub async fn setup(&self) -> Result<Vec<DeviceSnapshot>, TahomaError> {
        let response = self.http.get(self.url("setup")).send().await?;
        Ok(self.checked(response).await?.json::<Setup>().await?.devices)
    }

    pub async fn register_events(&self) -> Result<String, TahomaError> {
        let response = self.http.post(self.url("events/register")).send().await?;
        let listener = self.checked(response).await?.json::<Listener>().await?;
        if listener.id.trim().is_empty() {
            return Err(TahomaError::InvalidResponse("empty listener id".into()));
        }
        Ok(listener.id)
    }

    pub async fn fetch_events(&self, listener_id: &str) -> Result<Vec<Value>, TahomaError> {
        let path = format!("events/{}/fetch", urlencoding::encode(listener_id));
        let response = self.http.post(self.url(&path)).send().await?;
        Ok(self.checked_listener(response).await?.json().await?)
    }

    pub async fn unregister_events(&self, listener_id: &str) -> Result<(), TahomaError> {
        let path = format!("events/{}/unregister", urlencoding::encode(listener_id));
        let response = self.http.post(self.url(&path)).send().await?;
        self.checked_listener(response).await?;
        Ok(())
    }

    pub async fn send_command(
        &self,
        device_url: &str,
        command: &str,
        parameters: Vec<Value>,
    ) -> Result<(), TahomaError> {
        let response = self
            .http
            .post(self.url("exec/apply"))
            .json(&json!({
                "label": "Haven command",
                "actions": [{
                    "deviceURL": device_url,
                    "commands": [{"name": command, "parameters": parameters}],
                }],
            }))
            .send()
            .await?;
        self.checked(response).await?;
        Ok(())
    }

    async fn checked(&self, response: reqwest::Response) -> Result<reqwest::Response, TahomaError> {
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(TahomaError::Authentication),
            StatusCode::TOO_MANY_REQUESTS => Err(TahomaError::RateLimited),
            status if !status.is_success() => Err(TahomaError::InvalidResponse(format!(
                "gateway HTTP status {status}"
            ))),
            _ => Ok(response),
        }
    }

    async fn checked_listener(
        &self,
        response: reqwest::Response,
    ) -> Result<reqwest::Response, TahomaError> {
        if response.status() == StatusCode::BAD_REQUEST
            || response.status() == StatusCode::NOT_FOUND
        {
            return Err(TahomaError::ListenerExpired);
        }
        self.checked(response).await
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_uses_the_official_local_api_root() {
        let config = TahomaConfig {
            host: "https://gateway-1234.local:8443/".into(),
            token: "token".into(),
            ..TahomaConfig::default()
        };
        let client = Client::new(&config).unwrap();
        assert_eq!(
            client.base_url,
            "https://gateway-1234.local:8443/enduser-mobile-web/1/enduserAPI"
        );
        assert_eq!(API_PATH, "enduser-mobile-web/1/enduserAPI");
    }

    #[test]
    fn fixture_client_does_not_change_the_production_root() {
        let client = Client::with_base_url("http://127.0.0.1:1234/api".into());
        assert_eq!(client.url("setup"), "http://127.0.0.1:1234/api/setup");
    }
}
