use std::{collections::HashSet, time::Duration};

use futures::StreamExt;
use reqwest::Url;
use serde::Deserialize;

use super::NukiError;

const DISCOVERY_URL: &str = "https://api.nuki.io/discover/bridges";
const MAX_RESPONSE_BYTES: usize = 64 * 1024;
const MAX_BRIDGES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredBridge {
    pub id: String,
    pub name: String,
    pub host: String,
}

pub async fn discover(timeout_seconds: u64) -> Result<Vec<DiscoveredBridge>, NukiError> {
    discover_at(DISCOVERY_URL, timeout_seconds).await
}

pub async fn authorize(host: &str, timeout_seconds: u64) -> Result<String, NukiError> {
    let base = bridge_origin(host)?;
    let url = base
        .join("auth")
        .map_err(|_| NukiError::InvalidResponse("invalid bridge authorization endpoint".into()))?;
    let response = client(timeout_seconds)?
        .get(url)
        .send()
        .await
        .map_err(|_| NukiError::Request)?;
    let status = response.status();
    if status == reqwest::StatusCode::FORBIDDEN {
        return Err(NukiError::Rejected(
            "button authorization is disabled on this bridge".into(),
        ));
    }
    if !status.is_success() {
        return Err(NukiError::Http(status));
    }
    let result: Authorization = serde_json::from_slice(&bounded_body(response).await?)
        .map_err(|_| NukiError::InvalidResponse("authorization response is malformed".into()))?;
    if !result.success {
        return Err(NukiError::Rejected(
            "bridge button was not pressed in time".into(),
        ));
    }
    result
        .token
        .filter(|token| !token.is_empty())
        .ok_or_else(|| NukiError::InvalidResponse("authorization returned no token".into()))
}

async fn discover_at(url: &str, timeout_seconds: u64) -> Result<Vec<DiscoveredBridge>, NukiError> {
    let response = client(timeout_seconds)?
        .get(url)
        .send()
        .await
        .map_err(|_| NukiError::Request)?;
    if !response.status().is_success() {
        return Err(NukiError::Http(response.status()));
    }
    let result: Discovery = serde_json::from_slice(&bounded_body(response).await?)
        .map_err(|_| NukiError::InvalidResponse("bridge discovery response is malformed".into()))?;
    if result.error_code != 0 {
        return Err(NukiError::Rejected(format!(
            "discovery returned error code {}",
            result.error_code
        )));
    }
    if result.bridges.len() > MAX_BRIDGES {
        return Err(NukiError::InvalidResponse(
            "bridge discovery exceeds the 32-bridge limit".into(),
        ));
    }
    let mut hosts = HashSet::new();
    Ok(result
        .bridges
        .into_iter()
        .filter(|bridge| bridge.ip != "0.0.0.0" && bridge.port != 0)
        .filter_map(|bridge| {
            let host = format!("http://{}:{}", bridge.ip, bridge.port);
            bridge_origin(&host).ok()?;
            hosts.insert(host.clone()).then(|| DiscoveredBridge {
                id: format!("nuki-{}", bridge.bridge_id),
                name: format!("Nuki Bridge {}", bridge.bridge_id),
                host,
            })
        })
        .collect())
}

fn client(timeout_seconds: u64) -> Result<reqwest::Client, NukiError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_seconds))
        .build()
        .map_err(|_| NukiError::Request)
}

fn bridge_origin(host: &str) -> Result<Url, NukiError> {
    let url = Url::parse(host.trim())
        .map_err(|_| NukiError::InvalidResponse("invalid bridge origin".into()))?;
    if url.scheme() != "http"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(NukiError::InvalidResponse(
            "bridge origin must be credential-free HTTP".into(),
        ));
    }
    Ok(url)
}

async fn bounded_body(response: reqwest::Response) -> Result<Vec<u8>, NukiError> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(NukiError::InvalidResponse(
            "setup response exceeds the 64 KiB limit".into(),
        ));
    }
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| NukiError::Request)?;
        if body.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(NukiError::InvalidResponse(
                "setup response exceeds the 64 KiB limit".into(),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Discovery {
    #[serde(default)]
    bridges: Vec<DiscoveryBridge>,
    #[serde(default)]
    error_code: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiscoveryBridge {
    bridge_id: u64,
    ip: String,
    port: u16,
}

#[derive(Debug, Deserialize)]
struct Authorization {
    success: bool,
    token: Option<String>,
}

#[cfg(test)]
mod tests {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::*;

    async fn server(body: &'static str) -> (String, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = [0_u8; 2048];
            let read = stream.read(&mut request).await.unwrap();
            assert!(String::from_utf8_lossy(&request[..read]).starts_with("GET "));
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });
        (format!("http://{address}"), task)
    }

    #[tokio::test]
    async fn discovery_filters_disabled_and_duplicate_bridge_origins() {
        let (url, task) = server(
            r#"{"bridges":[{"bridgeId":1,"ip":"192.168.1.50","port":8080},{"bridgeId":2,"ip":"0.0.0.0","port":0},{"bridgeId":3,"ip":"192.168.1.50","port":8080}],"errorCode":0}"#,
        )
        .await;
        let bridges = discover_at(&url, 5).await.unwrap();
        task.await.unwrap();
        assert_eq!(bridges.len(), 1);
        assert_eq!(bridges[0].host, "http://192.168.1.50:8080");
    }

    #[tokio::test]
    async fn button_authorization_returns_the_new_token() {
        let (host, task) = server(r#"{"success":true,"token":"private-token"}"#).await;
        let token = authorize(&host, 5).await.unwrap();
        task.await.unwrap();
        assert_eq!(token, "private-token");
    }

    #[test]
    fn authorization_rejects_origins_with_embedded_credentials() {
        assert!(bridge_origin("http://token@bridge.local:8080").is_err());
    }
}
