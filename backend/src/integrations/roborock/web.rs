use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use hmac::{Hmac, Mac};
use md5::Md5;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use ts_rs::TS;

use crate::config::RoborockConfig;

use super::mapping::{self, DeviceSnapshot};

const ROOTS: [&str; 4] = [
    "https://usiot.roborock.com",
    "https://euiot.roborock.com",
    "https://cniot.roborock.com",
    "https://ruiot.roborock.com",
];
const MAX_BYTES: usize = 4 * 1_048_576;

#[derive(Debug, Error)]
pub enum RoborockError {
    #[error("Roborock credentials were rejected")]
    Authentication,
    #[error("Roborock rate limited the request")]
    RateLimited,
    #[error("Roborock returned HTTP {0}")]
    Http(StatusCode),
    #[error("Roborock request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Roborock returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Roborock MQTT request failed: {0}")]
    Mqtt(String),
    #[error("this Roborock device protocol is not supported")]
    UnsupportedDeviceProtocol,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RoborockLoginContext {
    pub email: String,
    pub base_url: String,
    pub country: String,
    pub country_code: String,
    pub device_identifier: String,
}

#[derive(Debug, Clone)]
pub struct LoginResult {
    pub context: RoborockLoginContext,
    pub token: String,
    pub rriot_u: String,
    pub rriot_s: String,
    pub rriot_h: String,
    pub rriot_k: String,
    pub api_url: String,
    pub mqtt_url: String,
}

pub struct Client {
    http: reqwest::Client,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, RoborockError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .build()?,
        })
    }

    pub async fn request_code(
        &self,
        email: &str,
        region: &str,
    ) -> Result<RoborockLoginContext, RoborockError> {
        let email = email.trim().to_ascii_lowercase();
        if email.len() > 320 || !email.contains('@') {
            return Err(RoborockError::InvalidResponse(
                "invalid account email".into(),
            ));
        }
        let roots: &[&str] = match region {
            "us" => &ROOTS[0..1],
            "eu" => &ROOTS[1..2],
            "cn" => &ROOTS[2..3],
            "ru" => &ROOTS[3..4],
            "auto" => &ROOTS,
            _ => {
                return Err(RoborockError::InvalidResponse(
                    "unsupported account region".into(),
                ));
            }
        };
        let (base_url, country, country_code) = self.resolve(&email, roots).await?;
        let context = RoborockLoginContext {
            email,
            base_url,
            country,
            country_code,
            device_identifier: URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().as_bytes()),
        };
        let client_id = client_id(&context);
        let response = self
            .http
            .post(format!("{}/api/v4/email/code/send", context.base_url))
            .header("header_clientid", client_id)
            .header("header_clientlang", "en")
            .form(&[
                ("email", context.email.as_str()),
                ("type", "login"),
                ("platform", ""),
            ])
            .send()
            .await?;
        let value = response_json(response).await?;
        ensure_code(&value)?;
        Ok(context)
    }

    pub async fn login(
        &self,
        context: RoborockLoginContext,
        code: &str,
    ) -> Result<LoginResult, RoborockError> {
        if !ROOTS.iter().any(|root| context.base_url == *root)
            || code.len() > 20
            || !code.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(RoborockError::InvalidResponse(
                "invalid login continuation".into(),
            ));
        }
        let client_id = client_id(&context);
        let signing_seed = URL_SAFE_NO_PAD.encode(&uuid::Uuid::new_v4().as_bytes()[..12]);
        let sign = self
            .http
            .post(format!("{}/api/v3/key/sign", context.base_url))
            .header("header_clientid", &client_id)
            .query(&[("s", &signing_seed)])
            .send()
            .await?;
        let sign = response_json(sign)
            .await?
            .pointer("/data/k")
            .and_then(Value::as_str)
            .ok_or_else(|| RoborockError::InvalidResponse("missing login signing key".into()))?
            .to_owned();
        let response = self
            .http
            .post(format!("{}/api/v4/auth/email/login/code", context.base_url))
            .header("header_clientid", client_id)
            .header("x-mercy-ks", signing_seed)
            .header("x-mercy-k", sign)
            .header("header_clientlang", "en")
            .header("header_appversion", "4.54.02")
            .header("header_phonesystem", "iOS")
            .header("header_phonemodel", "iPhone16,1")
            .form(&[
                ("country", context.country.as_str()),
                ("countryCode", context.country_code.as_str()),
                ("email", context.email.as_str()),
                ("code", code),
                ("majorVersion", "14"),
                ("minorVersion", "0"),
            ])
            .send()
            .await?;
        let value = response_json(response).await?;
        ensure_code(&value)?;
        let data = value
            .get("data")
            .ok_or_else(|| RoborockError::InvalidResponse("missing account data".into()))?;
        Ok(LoginResult {
            context,
            token: required(data, "/token")?,
            rriot_u: required(data, "/rriot/u")?,
            rriot_s: required(data, "/rriot/s")?,
            rriot_h: required(data, "/rriot/h")?,
            rriot_k: required(data, "/rriot/k")?,
            api_url: required(data, "/rriot/r/a")?,
            mqtt_url: required(data, "/rriot/r/m")?,
        })
    }

    pub async fn devices(
        &self,
        config: &RoborockConfig,
    ) -> Result<Vec<DeviceSnapshot>, RoborockError> {
        let headers = [
            ("header_clientid", client_id_config(config)),
            ("Authorization", config.token.clone()),
        ];
        let response = self
            .http
            .get(format!("{}/api/v1/getHomeDetail", config.base_url))
            .header(headers[0].0, &headers[0].1)
            .header(headers[1].0, &headers[1].1)
            .send()
            .await?;
        let value = response_json(response).await?;
        ensure_code(&value)?;
        let home_id = value
            .pointer("/data/rrHomeId")
            .and_then(Value::as_i64)
            .ok_or_else(|| RoborockError::InvalidResponse("missing home ID".into()))?;
        let path = format!("/v3/user/homes/{home_id}");
        let response = self
            .http
            .get(format!("{}{}", config.api_url, path))
            .header("Authorization", hawk(config, &path)?)
            .send()
            .await?;
        let value = response_json(response).await?;
        if value.get("success").and_then(Value::as_bool) != Some(true) {
            return Err(RoborockError::Authentication);
        }
        mapping::home(
            value
                .get("result")
                .ok_or_else(|| RoborockError::InvalidResponse("missing home inventory".into()))?,
        )
    }

    async fn resolve(
        &self,
        email: &str,
        roots: &[&str],
    ) -> Result<(String, String, String), RoborockError> {
        for root in roots {
            let response = self
                .http
                .post(format!("{root}/api/v1/getUrlByEmail"))
                .query(&[("email", email), ("needtwostepauth", "false")])
                .send()
                .await?;
            let value = response_json(response).await?;
            if value.get("code").and_then(Value::as_i64) == Some(200) {
                let url = required(&value, "/data/url")?;
                let normalized = ROOTS
                    .iter()
                    .find(|root| url.trim_end_matches('/') == **root)
                    .ok_or_else(|| {
                        RoborockError::InvalidResponse(
                            "account resolved to an unsupported service host".into(),
                        )
                    })?;
                return Ok((
                    (*normalized).into(),
                    required(&value, "/data/country")?,
                    required(&value, "/data/countrycode")?,
                ));
            }
        }
        Err(RoborockError::Authentication)
    }
}

async fn response_json(response: reqwest::Response) -> Result<Value, RoborockError> {
    let status = response.status();
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(RoborockError::RateLimited);
    }
    if !status.is_success() {
        return Err(RoborockError::Http(status));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_BYTES {
        return Err(RoborockError::InvalidResponse("payload too large".into()));
    }
    serde_json::from_slice(&bytes)
        .map_err(|error| RoborockError::InvalidResponse(error.to_string()))
}
fn ensure_code(value: &Value) -> Result<(), RoborockError> {
    match value.get("code").and_then(Value::as_i64) {
        Some(200) => Ok(()),
        Some(9002) => Err(RoborockError::RateLimited),
        Some(_) => Err(RoborockError::Authentication),
        None => Err(RoborockError::InvalidResponse(
            "missing response code".into(),
        )),
    }
}
fn required(value: &Value, pointer: &str) -> Result<String, RoborockError> {
    value
        .pointer(pointer)
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_i64().map(|value| value.to_string()))
        })
        .filter(|value| !value.is_empty() && value.len() <= 4096)
        .ok_or_else(|| RoborockError::InvalidResponse(format!("missing {pointer}")))
}
fn client_id(context: &RoborockLoginContext) -> String {
    let mut hash = Md5::new();
    hash.update(context.email.as_bytes());
    hash.update(context.device_identifier.as_bytes());
    STANDARD.encode(hash.finalize())
}
fn client_id_config(config: &RoborockConfig) -> String {
    let mut hash = Md5::new();
    hash.update(config.email.as_bytes());
    hash.update(config.device_identifier.as_bytes());
    STANDARD.encode(hash.finalize())
}
fn hawk(config: &RoborockConfig, path: &str) -> Result<String, RoborockError> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| RoborockError::InvalidResponse("invalid clock".into()))?
        .as_secs();
    let nonce = URL_SAFE_NO_PAD.encode(&uuid::Uuid::new_v4().as_bytes()[..6]);
    let path_hash = hex::encode(Md5::digest(path.as_bytes()));
    let pre = format!(
        "{}:{}:{nonce}:{timestamp}:{path_hash}::",
        config.rriot_u, config.rriot_s
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(config.rriot_h.as_bytes())
        .map_err(|_| RoborockError::InvalidResponse("invalid account signing key".into()))?;
    mac.update(pre.as_bytes());
    Ok(format!(
        "Hawk id=\"{}\",s=\"{}\",ts=\"{timestamp}\",nonce=\"{nonce}\",mac=\"{}\"",
        config.rriot_u,
        config.rriot_s,
        STANDARD.encode(mac.finalize().into_bytes())
    ))
}
