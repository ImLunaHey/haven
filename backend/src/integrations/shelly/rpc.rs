use crate::config::{ShellyConfig, ShellyDeviceConfig};
use anyhow::{Context, Result, bail, ensure};
use rand::RngExt;
use reqwest::{Client, StatusCode, header::WWW_AUTHENTICATE};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use tokio::sync::Mutex;

const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;

#[derive(Clone)]
pub(super) struct RpcClient {
    client: Client,
    rpc_url: String,
    password: String,
    request_id: Arc<AtomicU64>,
    digest: Arc<Mutex<Option<DigestSession>>>,
}

#[derive(Clone)]
struct DigestSession {
    realm: String,
    nonce: String,
    nonce_value: Value,
    count: u32,
}

#[derive(Deserialize)]
struct RpcResponse {
    #[serde(default)]
    result: Option<Value>,
    #[serde(default)]
    error: Option<RpcError>,
}

#[derive(Deserialize)]
struct RpcError {
    code: i64,
    message: String,
}

impl RpcClient {
    pub fn new(device: &ShellyDeviceConfig, config: &ShellyConfig) -> Result<Self> {
        let client = Client::builder()
            .danger_accept_invalid_certs(!device.verify_tls)
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .user_agent("Haven Shelly integration")
            .build()
            .context("could not create Shelly HTTP client")?;
        Ok(Self {
            client,
            rpc_url: format!("{}/rpc", device.base_url.trim_end_matches('/')),
            password: device.password.clone(),
            request_id: Arc::new(AtomicU64::new(1)),
            digest: Arc::new(Mutex::new(None)),
        })
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.request_id.fetch_add(1, Ordering::Relaxed);
        let session = self.next_auth(method).await;
        let response = self.send(id, method, params.clone(), session).await?;
        if response.status() != StatusCode::UNAUTHORIZED {
            return decode(response).await;
        }
        ensure!(
            !self.password.is_empty(),
            "Shelly device requires a password"
        );
        let challenge = response
            .headers()
            .get(WWW_AUTHENTICATE)
            .context("Shelly authentication challenge was missing")?
            .to_str()
            .context("Shelly authentication challenge was invalid")?;
        *self.digest.lock().await = Some(parse_challenge(challenge)?);
        let auth = self
            .next_auth(method)
            .await
            .context("Shelly digest session was not created")?;
        let response = self.send(id, method, params, Some(auth)).await?;
        if response.status() == StatusCode::UNAUTHORIZED {
            *self.digest.lock().await = None;
            bail!("Shelly authentication was rejected");
        }
        decode(response).await
    }

    async fn send(
        &self,
        id: u64,
        method: &str,
        params: Value,
        auth: Option<Value>,
    ) -> Result<reqwest::Response> {
        let mut body = json!({"id": id, "src": "haven", "method": method});
        if !params.is_null() {
            body["params"] = params;
        }
        if let Some(auth) = auth {
            body["auth"] = auth;
        }
        self.client
            .post(&self.rpc_url)
            .json(&body)
            .send()
            .await
            .context("Shelly RPC request failed")
    }

    async fn next_auth(&self, _method: &str) -> Option<Value> {
        let mut guard = self.digest.lock().await;
        let session = guard.as_mut()?;
        session.count = session.count.saturating_add(1);
        let nc = format!("{:08x}", session.count);
        let cnonce = rand::rng().random_range(1_u64..=u32::MAX as u64);
        let ha1 = sha256(&format!("admin:{}:{}", session.realm, self.password));
        let ha2 = sha256("POST:/rpc");
        let response = sha256(&format!("{ha1}:{}:{nc}:{cnonce}:auth:{ha2}", session.nonce));
        Some(json!({
            "realm": session.realm,
            "username": "admin",
            "nonce": session.nonce_value,
            "cnonce": cnonce,
            "nc": nc,
            "response": response,
            "algorithm": "SHA-256"
        }))
    }
}

async fn decode(response: reqwest::Response) -> Result<Value> {
    let status = response.status();
    ensure!(status.is_success(), "Shelly RPC returned HTTP {status}");
    ensure!(
        response
            .content_length()
            .is_none_or(|size| size <= MAX_RESPONSE_BYTES as u64),
        "Shelly RPC response exceeded two MiB"
    );
    let bytes = response
        .bytes()
        .await
        .context("could not read Shelly RPC response")?;
    ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "Shelly RPC response exceeded two MiB"
    );
    let response: RpcResponse =
        serde_json::from_slice(&bytes).context("invalid Shelly RPC response")?;
    if let Some(error) = response.error {
        bail!("Shelly RPC error {}: {}", error.code, error.message);
    }
    response.result.context("Shelly RPC response had no result")
}

fn parse_challenge(header: &str) -> Result<DigestSession> {
    let header = header
        .trim()
        .strip_prefix("Digest ")
        .context("unsupported Shelly authentication scheme")?;
    let mut realm = None;
    let mut nonce = None;
    for part in header.split(',') {
        let Some((key, value)) = part.trim().split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        match key.trim() {
            "realm" => realm = Some(value.to_owned()),
            "nonce" => nonce = Some(value.to_owned()),
            _ => {}
        }
    }
    let realm = realm.context("Shelly digest realm was missing")?;
    let nonce = nonce.context("Shelly digest nonce was missing")?;
    let nonce_value = nonce
        .parse::<u64>()
        .map_or_else(|_| Value::String(nonce.clone()), |value| json!(value));
    Ok(DigestSession {
        realm,
        nonce,
        nonce_value,
        count: 0,
    })
}

fn sha256(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

pub(super) fn websocket_auth(challenge: &str, password: &str) -> Result<Value> {
    let challenge: Value = serde_json::from_str(challenge)
        .context("invalid Shelly WebSocket authentication challenge")?;
    let realm = challenge
        .get("realm")
        .and_then(Value::as_str)
        .context("Shelly WebSocket challenge had no realm")?;
    let nonce_value = challenge
        .get("nonce")
        .cloned()
        .context("Shelly WebSocket challenge had no nonce")?;
    let nonce = nonce_value
        .as_str()
        .map(str::to_owned)
        .or_else(|| nonce_value.as_u64().map(|value| value.to_string()))
        .context("Shelly WebSocket challenge nonce was invalid")?;
    let nc = "00000001";
    let cnonce = rand::rng().random_range(1_u64..=u32::MAX as u64);
    let ha1 = sha256(&format!("admin:{realm}:{password}"));
    let ha2 = sha256("dummy_method:dummy_uri");
    let response = sha256(&format!("{ha1}:{nonce}:{nc}:{cnonce}:auth:{ha2}"));
    Ok(json!({
        "realm": realm, "username": "admin", "nonce": nonce_value,
        "cnonce": cnonce, "nc": nc, "response": response, "algorithm": "SHA-256"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_current_and_legacy_digest_challenges() {
        let current = parse_challenge("Digest qop=\"auth\", realm=\"shellyplus1-abc\", nonce=\"AAAA+123==\", algorithm=SHA-256").expect("current challenge");
        assert_eq!(current.realm, "shellyplus1-abc");
        assert_eq!(current.nonce_value, Value::String("AAAA+123==".into()));
        let legacy = parse_challenge("Digest realm=\"shellyplus1-abc\", nonce=\"1625053638\"")
            .expect("legacy challenge");
        assert_eq!(legacy.nonce_value, json!(1_625_053_638_u64));
    }

    #[test]
    fn sha256_matches_documented_digest_primitive() {
        assert_eq!(
            sha256("admin:realm:secret"),
            "2b71aed0ea3c86a30d1ff8712ef8524ce53a801fbf08aa0b9952744673c500cb"
        );
    }

    #[test]
    fn websocket_auth_uses_rpc_digest_shape() {
        let auth = websocket_auth(
            r#"{"auth_type":"digest","nonce":1625053638,"realm":"shellyplus1-abc","algorithm":"SHA-256"}"#,
            "secret",
        )
        .expect("WebSocket auth");
        assert_eq!(auth["realm"], "shellyplus1-abc");
        assert_eq!(auth["nonce"], 1_625_053_638_u64);
        assert_eq!(auth["algorithm"], "SHA-256");
        assert_eq!(auth["response"].as_str().map(str::len), Some(64));
    }
}
