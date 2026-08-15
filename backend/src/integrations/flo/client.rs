use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use chrono::{SecondsFormat, Utc};
use reqwest::{StatusCode, header};
use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;
use tokio::sync::Mutex;

use crate::config::FloConfig;

use super::mapping::DeviceSnapshot;

const AUTH_API: &str = "https://api.meetflo.com/api/v1";
const DEVICE_API: &str = "https://api-gw.meetflo.com/api/v2";

#[derive(Debug, Error)]
pub enum FloError {
    #[error("Flo authentication failed")]
    Authentication,
    #[error("Flo request was rate limited")]
    RateLimited,
    #[error("Flo returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Flo request failed: {0}")]
    Request(#[from] reqwest::Error),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    session: Arc<Mutex<Option<Session>>>,
    auth_api: String,
    device_api: String,
}

#[derive(Clone)]
struct Session {
    token: String,
    user_id: String,
    expires_at: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Authentication {
    token: String,
    token_payload: TokenPayload,
    token_expiration: u64,
}

#[derive(Deserialize)]
struct TokenPayload {
    timestamp: u64,
    user: TokenUser,
}

#[derive(Deserialize)]
struct TokenUser {
    user_id: String,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, FloError> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json, text/plain, */*"),
        );
        headers.insert(
            header::ORIGIN,
            header::HeaderValue::from_static("https://user.meetflo.com"),
        );
        headers.insert(
            header::REFERER,
            header::HeaderValue::from_static("https://user.meetflo.com/home"),
        );
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .default_headers(headers)
                .build()?,
            session: Arc::new(Mutex::new(None)),
            auth_api: AUTH_API.into(),
            device_api: DEVICE_API.into(),
        })
    }

    #[cfg(test)]
    fn with_apis(auth_api: String, device_api: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            session: Arc::new(Mutex::new(None)),
            auth_api,
            device_api,
        }
    }

    pub async fn devices(&self, config: &FloConfig) -> Result<Vec<DeviceSnapshot>, FloError> {
        let session = self.session(config).await?;
        let user = self
            .get(
                &format!(
                    "{}/users/{}?expand=locations",
                    self.device_api,
                    urlencoding::encode(&session.user_id)
                ),
                &session.token,
            )
            .await?;
        let locations = user
            .get("locations")
            .and_then(Value::as_array)
            .ok_or_else(|| FloError::InvalidResponse("missing locations".into()))?;
        let mut devices = Vec::new();
        for location in locations {
            let Some(location_id) = location.get("id").and_then(Value::as_str) else {
                continue;
            };
            let daily_gallons = self.consumption(location_id, &session.token).await.ok();
            let Some(inventory) = location.get("devices").and_then(Value::as_array) else {
                continue;
            };
            for item in inventory {
                let Some(mut snapshot) =
                    DeviceSnapshot::from_inventory(location_id, item, daily_gallons)
                else {
                    continue;
                };
                match self
                    .get(
                        &format!(
                            "{}/devices/{}",
                            self.device_api,
                            urlencoding::encode(&snapshot.id)
                        ),
                        &session.token,
                    )
                    .await
                {
                    Ok(raw) => snapshot = snapshot.with_raw(raw),
                    Err(FloError::Authentication) => return Err(FloError::Authentication),
                    Err(FloError::RateLimited) => return Err(FloError::RateLimited),
                    Err(error) => {
                        tracing::debug!(%error, device_id = snapshot.id, "Flo device refresh failed")
                    }
                }
                devices.push(snapshot);
            }
        }
        Ok(devices)
    }

    pub async fn set_valve(
        &self,
        config: &FloConfig,
        device_id: &str,
        open: bool,
    ) -> Result<Value, FloError> {
        let session = self.session(config).await?;
        let url = format!(
            "{}/devices/{}",
            self.device_api,
            urlencoding::encode(device_id)
        );
        let response = self
            .http
            .post(&url)
            .header(header::AUTHORIZATION, &session.token)
            .json(&json!({"valve":{"target": if open { "open" } else { "closed" }}}))
            .send()
            .await?;
        self.checked(response).await?;
        self.get(&url, &session.token).await
    }

    async fn consumption(&self, location_id: &str, token: &str) -> Result<f64, FloError> {
        let now = Utc::now();
        let start = now
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| FloError::InvalidResponse("invalid current date".into()))?
            .and_utc();
        let response = self
            .http
            .get(format!("{}/water/consumption", self.device_api))
            .header(header::AUTHORIZATION, token)
            .query(&[
                ("locationId", location_id),
                ("interval", "1h"),
                (
                    "startDate",
                    &start.to_rfc3339_opts(SecondsFormat::Millis, true),
                ),
                ("endDate", &now.to_rfc3339_opts(SecondsFormat::Millis, true)),
            ])
            .send()
            .await?;
        let value: Value = self.checked(response).await?.json().await?;
        value
            .pointer("/aggregations/sumTotalGallonsConsumed")
            .and_then(number)
            .ok_or_else(|| FloError::InvalidResponse("missing daily consumption".into()))
    }

    async fn session(&self, config: &FloConfig) -> Result<Session, FloError> {
        let now = epoch_seconds()?;
        if let Some(session) = self
            .session
            .lock()
            .await
            .as_ref()
            .filter(|session| session.expires_at > now.saturating_add(30))
            .cloned()
        {
            return Ok(session);
        }
        let response = self
            .http
            .post(format!("{}/users/auth", self.auth_api))
            .json(&json!({"username":config.username,"password":config.password}))
            .send()
            .await?;
        let authentication: Authentication = self.checked(response).await?.json().await?;
        if authentication.token.trim().is_empty()
            || authentication.token_payload.user.user_id.trim().is_empty()
        {
            return Err(FloError::InvalidResponse("empty token or user id".into()));
        }
        let session = Session {
            token: authentication.token,
            user_id: authentication.token_payload.user.user_id,
            expires_at: authentication
                .token_payload
                .timestamp
                .saturating_add(authentication.token_expiration),
        };
        *self.session.lock().await = Some(session.clone());
        Ok(session)
    }

    async fn get(&self, url: &str, token: &str) -> Result<Value, FloError> {
        let response = self
            .http
            .get(url)
            .header(header::AUTHORIZATION, token)
            .send()
            .await?;
        Ok(self.checked(response).await?.json().await?)
    }

    async fn checked(&self, response: reqwest::Response) -> Result<reqwest::Response, FloError> {
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                *self.session.lock().await = None;
                Err(FloError::Authentication)
            }
            StatusCode::TOO_MANY_REQUESTS => Err(FloError::RateLimited),
            status if !status.is_success() => Err(FloError::InvalidResponse(format!(
                "provider HTTP status {status}"
            ))),
            _ => Ok(response),
        }
    }
}

fn epoch_seconds() -> Result<u64, FloError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .map_err(|_| FloError::InvalidResponse("system clock is before epoch".into()))
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clients_keep_the_v1_auth_and_v2_device_boundaries_separate() {
        let client = Client::with_apis(
            "http://127.0.0.1:1/api/v1".into(),
            "http://127.0.0.1:2/api/v2".into(),
        );
        assert_eq!(client.auth_api, "http://127.0.0.1:1/api/v1");
        assert_eq!(client.device_api, "http://127.0.0.1:2/api/v2");
        assert_eq!(AUTH_API, "https://api.meetflo.com/api/v1");
        assert_eq!(DEVICE_API, "https://api-gw.meetflo.com/api/v2");
    }
}
