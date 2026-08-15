use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::Utc;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

const OAUTH_URL: &str = "https://oauth.ring.com/oauth/token";
const CLIENT_ID: &str = "ring_official_android";

#[derive(Debug, thiserror::Error)]
pub enum RingError {
    #[error("Ring credentials were rejected")]
    Authentication,
    #[error("Ring requires a two-factor authentication code")]
    TwoFactorRequired,
    #[error("Ring rate limited the request")]
    RateLimited,
    #[error("Ring returned HTTP {0}")]
    Http(StatusCode),
    #[error("Ring request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Ring returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Ring command is not supported")]
    UnsupportedCommand,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct RingLoginInput {
    pub username: String,
    pub password: String,
    pub otp_code: Option<String>,
    pub hardware_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct RingLoginResult {
    pub two_factor_required: bool,
    pub hardware_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Token {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

impl Token {
    fn from_value(value: &Value) -> Result<Self, RingError> {
        let access_token = text(value.get("access_token"))
            .ok_or_else(|| RingError::InvalidResponse("missing access token".into()))?;
        let refresh_token = text(value.get("refresh_token"))
            .ok_or_else(|| RingError::InvalidResponse("missing refresh token".into()))?;
        let expires_in = value
            .get("expires_in")
            .and_then(Value::as_i64)
            .unwrap_or(3_600)
            .clamp(60, 31_536_000);
        Ok(Self {
            access_token,
            refresh_token,
            expires_at: Utc::now().timestamp() + expires_in,
        })
    }
}

pub async fn login(
    client: &Client,
    input: &RingLoginInput,
    hardware_id: &str,
) -> Result<Token, RingError> {
    let mut request = client
        .post(OAUTH_URL)
        .header("Authorization", basic_authorization())
        .header("User-Agent", "Haven/ring-integration")
        .header("hardware_id", hardware_id)
        .form(&[
            ("grant_type", "password"),
            ("client_id", CLIENT_ID),
            ("username", input.username.trim()),
            ("password", input.password.as_str()),
            ("scope", "client"),
        ]);
    if let Some(code) = input
        .otp_code
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        request = request
            .header("2fa-support", "true")
            .header("2fa-code", code);
    }
    token_response(request.send().await?).await
}

pub async fn refresh(
    client: &Client,
    refresh_token: &str,
    hardware_id: &str,
) -> Result<Token, RingError> {
    token_response(
        client
            .post(OAUTH_URL)
            .header("Authorization", basic_authorization())
            .header("User-Agent", "Haven/ring-integration")
            .header("hardware_id", hardware_id)
            .form(&[
                ("grant_type", "refresh_token"),
                ("client_id", CLIENT_ID),
                ("refresh_token", refresh_token),
                ("scope", "client"),
            ])
            .send()
            .await?,
    )
    .await
}

async fn token_response(response: reqwest::Response) -> Result<Token, RingError> {
    let status = response.status();
    let bytes = response.bytes().await?;
    if bytes.len() > 512 * 1024 {
        return Err(RingError::InvalidResponse(
            "OAuth response is too large".into(),
        ));
    }
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(RingError::RateLimited);
    }
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let description = value.to_string().to_ascii_lowercase();
    let needs_code = [
        "verification code",
        "verification_code",
        "2fa",
        "two-factor",
    ]
    .iter()
    .any(|needle| description.contains(needle));
    if needs_code && value.get("access_token").is_none() {
        return Err(RingError::TwoFactorRequired);
    }
    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        return Err(if needs_code {
            RingError::TwoFactorRequired
        } else {
            RingError::Authentication
        });
    }
    if value.get("error").is_some() {
        return Err(RingError::Authentication);
    }
    if !status.is_success() {
        return Err(RingError::Http(status));
    }
    Token::from_value(&value)
}

fn basic_authorization() -> String {
    format!("Basic {}", STANDARD.encode(format!("{CLIENT_ID}:")))
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 4096)
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_token_without_serialising_passwords() {
        let token = Token::from_value(&serde_json::json!({
            "access_token":"access", "refresh_token":"refresh", "expires_in":3600
        }))
        .unwrap();
        assert_eq!(token.access_token, "access");
        assert!(token.expires_at > Utc::now().timestamp());
    }
}
