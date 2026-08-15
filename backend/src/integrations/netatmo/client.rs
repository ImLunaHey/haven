use std::time::Duration;

use chrono::Utc;
use reqwest::{StatusCode, Url};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use thiserror::Error;

use crate::config::NetatmoConfig;

use super::mapping::DeviceSnapshot;

const API_ROOT: &str = "https://api.netatmo.com/";
const AUTHORIZE_URL: &str = "https://api.netatmo.com/oauth2/authorize";
const TOKEN_URL: &str = "https://api.netatmo.com/oauth2/token";
const MAX_BYTES: usize = 8 * 1_048_576;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Netatmo credentials were rejected")]
    Authentication,
    #[error("Netatmo permission is insufficient")]
    Forbidden,
    #[error("Netatmo rate limit was reached")]
    RateLimited,
    #[error("Netatmo returned HTTP {0}")]
    Http(StatusCode),
    #[error("Netatmo request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Netatmo returned invalid data: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct Token {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    pub expires_in: i64,
}

impl Token {
    pub fn expires_at(&self) -> i64 {
        Utc::now().timestamp().saturating_add(self.expires_in)
    }
}

#[derive(Debug, Clone)]
pub struct Inventory {
    pub devices: Vec<DeviceSnapshot>,
    pub events: Vec<Value>,
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    root: Url,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, Error> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
                .build()?,
            root: Url::parse(API_ROOT).map_err(|error| Error::Invalid(error.to_string()))?,
        })
    }

    pub fn authorization_url(&self, config: &NetatmoConfig, state: &str) -> Result<Url, Error> {
        let mut url =
            Url::parse(AUTHORIZE_URL).map_err(|error| Error::Invalid(error.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", &config.client_id)
            .append_pair("redirect_uri", &config.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", &config.scopes)
            .append_pair("state", state);
        Ok(url)
    }

    pub async fn exchange(&self, config: &NetatmoConfig, code: &str) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", &config.redirect_uri),
            ],
        )
        .await
    }

    pub async fn refresh(&self, config: &NetatmoConfig) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &config.refresh_token),
            ],
        )
        .await
    }

    async fn token(&self, config: &NetatmoConfig, fields: &[(&str, &str)]) -> Result<Token, Error> {
        let mut form = fields.to_vec();
        form.push(("client_id", &config.client_id));
        form.push(("client_secret", &config.client_secret));
        decode(status(self.http.post(TOKEN_URL).form(&form).send().await?).await?).await
    }

    pub async fn set_room(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        room_id: &str,
        mode: &str,
        temperature: Option<f64>,
    ) -> Result<(), Error> {
        let mut fields = vec![
            ("home_id".to_owned(), home_id.to_owned()),
            ("room_id".to_owned(), room_id.to_owned()),
            ("mode".to_owned(), mode.to_owned()),
        ];
        if let Some(value) = temperature {
            fields.push(("temp".to_owned(), value.to_string()));
        }
        self.api_owned(config, "api/setroomthermpoint", &fields)
            .await
            .map(|_| ())
    }

    pub async fn register_webhook(&self, config: &NetatmoConfig) -> Result<(), Error> {
        if config.webhook_url.is_empty() {
            return Ok(());
        }
        self.api(config, "api/addwebhook", &[("url", &config.webhook_url)])
            .await
            .map(|_| ())
    }

    pub async fn drop_webhook(&self, config: &NetatmoConfig) -> Result<(), Error> {
        self.api(config, "api/dropwebhook", &[]).await.map(|_| ())
    }

    pub async fn set_home_mode(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        mode: &str,
    ) -> Result<(), Error> {
        self.api(
            config,
            "api/setthermmode",
            &[("home_id", home_id), ("mode", mode)],
        )
        .await
        .map(|_| ())
    }

    pub async fn set_module_value(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        module_id: &str,
        key: &str,
        value: Value,
    ) -> Result<(), Error> {
        if !matches!(key, "floodlight" | "monitoring" | "on" | "brightness") {
            return Err(Error::Invalid("unsupported module command".into()));
        }
        let mut module = Map::new();
        module.insert("id".into(), Value::String(module_id.into()));
        module.insert(key.into(), value);
        let payload = json!({"home":{"id":home_id,"modules":[Value::Object(module)]}});
        let url = self
            .root
            .join("api/setstate")
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let response = self
            .http
            .post(url)
            .bearer_auth(&config.access_token)
            .json(&payload)
            .send()
            .await?;
        let value: Value = decode(status(response).await?).await?;
        ensure_api_ok(&value)
    }

    pub async fn snapshot(
        &self,
        config: &NetatmoConfig,
        device: &DeviceSnapshot,
    ) -> Result<reqwest::Response, Error> {
        let base = device
            .raw
            .get("vpn_url")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Invalid("camera snapshot URL unavailable".into()))?;
        let base = Url::parse(base).map_err(|error| Error::Invalid(error.to_string()))?;
        if base.scheme() != "https" || base.host_str().is_none() {
            return Err(Error::Invalid("camera snapshot URL was invalid".into()));
        }
        let url = base
            .join("/live/snapshot_720.jpg")
            .map_err(|error| Error::Invalid(error.to_string()))?;
        status(
            self.http
                .get(url)
                .bearer_auth(&config.access_token)
                .send()
                .await?,
        )
        .await
    }

    pub(super) async fn api(
        &self,
        config: &NetatmoConfig,
        endpoint: &str,
        fields: &[(&str, &str)],
    ) -> Result<Value, Error> {
        let owned = fields
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect::<Vec<_>>();
        self.api_owned(config, endpoint, &owned).await
    }

    async fn api_owned(
        &self,
        config: &NetatmoConfig,
        endpoint: &str,
        fields: &[(String, String)],
    ) -> Result<Value, Error> {
        let url = self
            .root
            .join(endpoint)
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let response = self
            .http
            .post(url)
            .bearer_auth(&config.access_token)
            .form(fields)
            .send()
            .await?;
        let value: Value = decode(status(response).await?).await?;
        ensure_api_ok(&value)?;
        Ok(value)
    }
}

fn ensure_api_ok(value: &Value) -> Result<(), Error> {
    if value
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status != "ok")
        || value.get("error").is_some()
    {
        return Err(Error::Invalid("provider reported an API error".into()));
    }
    Ok(())
}

async fn status(response: reqwest::Response) -> Result<reqwest::Response, Error> {
    match response.status() {
        status if status.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED => Err(Error::Authentication),
        StatusCode::FORBIDDEN => Err(Error::Forbidden),
        StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
        status => Err(Error::Http(status)),
    }
}

async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, Error> {
    if response
        .content_length()
        .is_some_and(|length| length as usize > MAX_BYTES)
    {
        return Err(Error::Invalid("response too large".into()));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_BYTES {
        return Err(Error::Invalid("response too large".into()));
    }
    serde_json::from_slice(&bytes).map_err(|error| Error::Invalid(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_error_envelopes_are_rejected() {
        assert!(ensure_api_ok(&json!({"status":"ok","body":{}})).is_ok());
        assert!(ensure_api_ok(&json!({"status":"error"})).is_err());
        assert!(ensure_api_ok(&json!({"error":{"code":3}})).is_err());
    }
}
