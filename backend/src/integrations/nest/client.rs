use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::Utc;
use reqwest::{Method, StatusCode, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use thiserror::Error;

use crate::config::NestConfig;

use super::mapping::{Command, DeviceSnapshot};

const SDM_ROOT: &str = "https://smartdevicemanagement.googleapis.com/v1/";
const TOKEN_URL: &str = "https://www.googleapis.com/oauth2/v4/token";
const PUBSUB_ROOT: &str = "https://pubsub.googleapis.com/v1/";
const MAX_RESPONSE_BYTES: usize = 4 * 1_048_576;
const MAX_DEVICES: usize = 500;
const MAX_MESSAGES: usize = 100;

#[derive(Debug, Error)]
pub enum NestError {
    #[error("Google Device Access credentials were rejected")]
    Authentication,
    #[error("Google Device Access is missing a required permission")]
    Forbidden,
    #[error("Google Device Access rate limit was reached")]
    RateLimited,
    #[error("Google Device Access returned HTTP {0}")]
    Http(StatusCode),
    #[error("Google Device Access request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Google Device Access returned an invalid response: {0}")]
    InvalidResponse(String),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    sdm_root: Url,
    pubsub_root: Url,
    token_url: Url,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    pub expires_in: i64,
}

impl OAuthToken {
    pub fn expires_at(&self) -> i64 {
        Utc::now().timestamp().saturating_add(self.expires_in)
    }
}

#[derive(Debug, Deserialize)]
struct DeviceList {
    #[serde(default)]
    devices: Vec<DeviceSnapshot>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullResponse {
    #[serde(default)]
    received_messages: Vec<ReceivedMessage>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReceivedMessage {
    ack_id: String,
    message: PubSubMessage,
}

#[derive(Debug, Deserialize)]
struct PubSubMessage {
    data: String,
}

#[derive(Debug, Clone)]
pub struct PubSubBatch {
    pub acknowledgement_ids: Vec<String>,
    pub payloads: Vec<Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PullRequest {
    max_messages: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AcknowledgeRequest<'a> {
    ack_ids: &'a [String],
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, NestError> {
        Self::with_roots(timeout_seconds, SDM_ROOT, PUBSUB_ROOT, TOKEN_URL)
    }

    fn with_roots(
        timeout_seconds: u64,
        sdm_root: &str,
        pubsub_root: &str,
        token_url: &str,
    ) -> Result<Self, NestError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
                .build()?,
            sdm_root: Url::parse(sdm_root)
                .map_err(|error| NestError::InvalidResponse(error.to_string()))?,
            pubsub_root: Url::parse(pubsub_root)
                .map_err(|error| NestError::InvalidResponse(error.to_string()))?,
            token_url: Url::parse(token_url)
                .map_err(|error| NestError::InvalidResponse(error.to_string()))?,
        })
    }

    pub fn authorization_url(config: &NestConfig, state: &str) -> Result<Url, NestError> {
        let mut url = Url::parse(&format!(
            "https://nestservices.google.com/partnerconnections/{}/auth",
            config.project_id.trim()
        ))
        .map_err(|error| NestError::InvalidResponse(error.to_string()))?;
        url.query_pairs_mut()
            .append_pair("redirect_uri", config.redirect_uri.trim())
            .append_pair("access_type", "offline")
            .append_pair("prompt", "consent")
            .append_pair("client_id", config.client_id.trim())
            .append_pair("response_type", "code")
            .append_pair(
                "scope",
                "https://www.googleapis.com/auth/sdm.service https://www.googleapis.com/auth/pubsub",
            )
            .append_pair("state", state);
        Ok(url)
    }

    pub async fn exchange_code(
        &self,
        config: &NestConfig,
        code: &str,
    ) -> Result<OAuthToken, NestError> {
        self.token(&[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", config.redirect_uri.as_str()),
        ])
        .await
    }

    pub async fn refresh(&self, config: &NestConfig) -> Result<OAuthToken, NestError> {
        self.token(&[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("refresh_token", config.refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .await
    }

    pub async fn devices(&self, config: &NestConfig) -> Result<Vec<DeviceSnapshot>, NestError> {
        let path = format!("enterprises/{}/devices", config.project_id.trim());
        let response: DeviceList = self.sdm(config, Method::GET, &path, None::<&()>).await?;
        if response.devices.len() > MAX_DEVICES {
            return Err(NestError::InvalidResponse(format!(
                "device inventory exceeded {MAX_DEVICES} entries"
            )));
        }
        Ok(response.devices)
    }

    pub async fn command(
        &self,
        config: &NestConfig,
        resource_name: &str,
        command: &Command,
    ) -> Result<(), NestError> {
        let path = format!("{}:executeCommand", safe_resource(resource_name)?);
        let body = serde_json::json!({"command": command.name, "params": command.params});
        let _: Value = self.sdm(config, Method::POST, &path, Some(&body)).await?;
        Ok(())
    }

    pub async fn event_image(
        &self,
        config: &NestConfig,
        resource_name: &str,
        event_id: &str,
    ) -> Result<reqwest::Response, NestError> {
        let command = Command {
            name: "sdm.devices.commands.CameraEventImage.GenerateImage".into(),
            params: serde_json::json!({"eventId": event_id}),
        };
        let path = format!("{}:executeCommand", safe_resource(resource_name)?);
        let body = serde_json::json!({"command": command.name, "params": command.params});
        let generated: Value = self.sdm(config, Method::POST, &path, Some(&body)).await?;
        let url = generated
            .pointer("/results/url")
            .and_then(Value::as_str)
            .ok_or_else(|| NestError::InvalidResponse("event image URL was missing".into()))?;
        let token = generated
            .pointer("/results/token")
            .and_then(Value::as_str)
            .ok_or_else(|| NestError::InvalidResponse("event image token was missing".into()))?;
        let url = Url::parse(url).map_err(|error| NestError::InvalidResponse(error.to_string()))?;
        if url.scheme() != "https" || url.host_str().is_none() || !url.username().is_empty() {
            return Err(NestError::InvalidResponse(
                "event image URL was not a safe HTTPS URL".into(),
            ));
        }
        let response = self
            .http
            .get(url)
            .header(reqwest::header::AUTHORIZATION, format!("Basic {token}"))
            .send()
            .await?;
        map_status(response).await
    }

    pub async fn pull_events(&self, config: &NestConfig) -> Result<PubSubBatch, NestError> {
        let subscription = safe_subscription(&config.subscription_name)?;
        let url = self
            .pubsub_root
            .join(&format!("{subscription}:pull"))
            .map_err(|error| NestError::InvalidResponse(error.to_string()))?;
        let response: PullResponse = self
            .bearer_json(
                config,
                Method::POST,
                url,
                Some(&PullRequest {
                    max_messages: MAX_MESSAGES,
                }),
            )
            .await?;
        let mut acknowledgement_ids = Vec::with_capacity(response.received_messages.len());
        let mut payloads = Vec::with_capacity(response.received_messages.len());
        for received in response.received_messages {
            let bytes = STANDARD.decode(received.message.data).map_err(|error| {
                NestError::InvalidResponse(format!("invalid Pub/Sub message encoding: {error}"))
            })?;
            let value = serde_json::from_slice(&bytes).map_err(|error| {
                NestError::InvalidResponse(format!("invalid Pub/Sub event: {error}"))
            })?;
            acknowledgement_ids.push(received.ack_id);
            payloads.push(value);
        }
        Ok(PubSubBatch {
            acknowledgement_ids,
            payloads,
        })
    }

    pub async fn acknowledge(
        &self,
        config: &NestConfig,
        acknowledgement_ids: &[String],
    ) -> Result<(), NestError> {
        if acknowledgement_ids.is_empty() {
            return Ok(());
        }
        let subscription = safe_subscription(&config.subscription_name)?;
        let url = self
            .pubsub_root
            .join(&format!("{subscription}:acknowledge"))
            .map_err(|error| NestError::InvalidResponse(error.to_string()))?;
        let _: Value = self
            .bearer_json(
                config,
                Method::POST,
                url,
                Some(&AcknowledgeRequest {
                    ack_ids: acknowledgement_ids,
                }),
            )
            .await?;
        Ok(())
    }

    async fn token(&self, form: &[(&str, &str)]) -> Result<OAuthToken, NestError> {
        let response = self
            .http
            .post(self.token_url.clone())
            .form(form)
            .send()
            .await?;
        let response = map_status(response).await?;
        decode(response).await
    }

    async fn sdm<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        config: &NestConfig,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, NestError> {
        let url = self
            .sdm_root
            .join(path)
            .map_err(|error| NestError::InvalidResponse(error.to_string()))?;
        self.bearer_json(config, method, url, body).await
    }

    async fn bearer_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        config: &NestConfig,
        method: Method,
        url: Url,
        body: Option<&B>,
    ) -> Result<T, NestError> {
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(&config.access_token);
        if let Some(body) = body {
            request = request.json(body);
        }
        decode(map_status(request.send().await?).await?).await
    }
}

fn safe_resource(value: &str) -> Result<&str, NestError> {
    if value.starts_with("enterprises/")
        && value.contains("/devices/")
        && !value.contains(['?', '#'])
    {
        Ok(value)
    } else {
        Err(NestError::InvalidResponse(
            "invalid device resource name".into(),
        ))
    }
}

fn safe_subscription(value: &str) -> Result<&str, NestError> {
    if value.starts_with("projects/")
        && value.contains("/subscriptions/")
        && !value.contains(['?', '#'])
    {
        Ok(value)
    } else {
        Err(NestError::InvalidResponse(
            "invalid Pub/Sub subscription name".into(),
        ))
    }
}

async fn map_status(response: reqwest::Response) -> Result<reqwest::Response, NestError> {
    match response.status() {
        status if status.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED => Err(NestError::Authentication),
        StatusCode::FORBIDDEN => Err(NestError::Forbidden),
        StatusCode::TOO_MANY_REQUESTS => Err(NestError::RateLimited),
        status => Err(NestError::Http(status)),
    }
}

async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, NestError> {
    if response
        .content_length()
        .is_some_and(|size| size as usize > MAX_RESPONSE_BYTES)
    {
        return Err(NestError::InvalidResponse("response was too large".into()));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(NestError::InvalidResponse("response was too large".into()));
    }
    serde_json::from_slice(&bytes).map_err(|error| NestError::InvalidResponse(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_url_contains_device_access_scopes_and_state() {
        let config = NestConfig {
            project_id: "project-id".into(),
            client_id: "client-id".into(),
            redirect_uri: "https://haven.example/api/integrations/nest/oauth/callback".into(),
            ..NestConfig::default()
        };
        let url = Client::authorization_url(&config, "opaque-state").unwrap();
        assert_eq!(url.domain(), Some("nestservices.google.com"));
        assert!(url.as_str().contains("sdm.service"));
        assert!(url.as_str().contains("opaque-state"));
    }

    #[test]
    fn rejects_resources_that_could_escape_the_api_path() {
        assert!(safe_resource("enterprises/a/devices/b").is_ok());
        assert!(safe_resource("https://example.test/devices/b").is_err());
        assert!(safe_subscription("projects/a/subscriptions/b").is_ok());
    }
}
