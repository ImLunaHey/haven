use super::WledSnapshot;
use crate::config::{WledConfig, WledDeviceConfig};
use anyhow::{Context, Result, ensure};
use reqwest::{Client, Url};
use serde_json::Value;

const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;

#[derive(Clone)]
pub struct WledClient {
    client: Client,
    base_url: Url,
}

impl WledClient {
    pub fn new(device: &WledDeviceConfig, config: &WledConfig) -> Result<Self> {
        Ok(Self {
            client: Client::builder()
                .danger_accept_invalid_certs(!device.verify_tls)
                .timeout(std::time::Duration::from_secs(config.timeout_seconds))
                .user_agent("Haven WLED integration")
                .build()
                .context("could not create WLED HTTP client")?,
            base_url: Url::parse(&format!("{}/", device.base_url.trim_end_matches('/')))
                .context("invalid WLED base URL")?,
        })
    }

    pub async fn snapshot(&self) -> Result<WledSnapshot> {
        let combined = self.get_json("json/si").await?;
        let state = combined
            .get("state")
            .cloned()
            .context("WLED response did not contain state")?;
        let info = combined
            .get("info")
            .cloned()
            .context("WLED response did not contain info")?;
        let effects = self.string_list("json/effects").await.unwrap_or_default();
        let palettes = self.string_list("json/palettes").await.unwrap_or_default();
        let presets = self.presets().await.unwrap_or_default();
        Ok(WledSnapshot {
            state,
            info,
            effects,
            palettes,
            presets,
        })
    }

    pub async fn update(&self, payload: &Value) -> Result<()> {
        self.request(self.client.post(self.endpoint("json/state")?).json(payload))
            .await?;
        Ok(())
    }

    pub fn websocket_url(&self) -> Result<Url> {
        let mut url = self.endpoint("ws")?;
        url.set_scheme(if url.scheme() == "https" { "wss" } else { "ws" })
            .map_err(|_| anyhow::anyhow!("could not build WLED WebSocket URL"))?;
        Ok(url)
    }

    async fn string_list(&self, path: &str) -> Result<Vec<String>> {
        let value = self.get_json(path).await?;
        value
            .as_array()
            .context("WLED catalogue was not an array")?
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .context("WLED catalogue entry was not text")
            })
            .collect()
    }

    async fn presets(&self) -> Result<Vec<(i64, String)>> {
        let value = self.get_json("presets.json").await?;
        let mut presets = value
            .as_object()
            .context("WLED presets were not an object")?
            .iter()
            .filter_map(|(id, preset)| {
                Some((
                    id.parse().ok()?,
                    preset.get("n")?.as_str()?.trim().to_owned(),
                ))
            })
            .filter(|(_, name)| !name.is_empty())
            .collect::<Vec<_>>();
        presets.sort_by_key(|(id, _)| *id);
        Ok(presets)
    }

    async fn get_json(&self, path: &str) -> Result<Value> {
        self.request(self.client.get(self.endpoint(path)?)).await
    }

    fn endpoint(&self, path: &str) -> Result<Url> {
        self.base_url
            .join(path)
            .context("could not build WLED endpoint")
    }

    async fn request(&self, request: reqwest::RequestBuilder) -> Result<Value> {
        let response = request
            .send()
            .await
            .context("WLED request failed")?
            .error_for_status()
            .context("WLED returned an error response")?;
        ensure!(
            response
                .content_length()
                .is_none_or(|size| size <= MAX_RESPONSE_BYTES as u64),
            "WLED response exceeded two MiB"
        );
        let bytes = response
            .bytes()
            .await
            .context("could not read WLED response")?;
        ensure!(
            bytes.len() <= MAX_RESPONSE_BYTES,
            "WLED response exceeded two MiB"
        );
        serde_json::from_slice(&bytes).context("WLED response was not valid JSON")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[tokio::test]
    async fn reads_catalogues_and_sends_state_updates() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            for _ in 0..5 {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let mut request = vec![0_u8; 4096];
                let read = stream.read(&mut request).await.expect("read");
                let request = String::from_utf8_lossy(&request[..read]);
                let body = if request.starts_with("GET /json/si") {
                    r#"{"state":{"on":true,"seg":[]},"info":{"ver":"0.15.0"}}"#
                } else if request.starts_with("GET /json/effects") {
                    r#"["Solid","Breathe"]"#
                } else if request.starts_with("GET /json/palettes") {
                    r#"["Default","Party"]"#
                } else if request.starts_with("GET /presets.json") {
                    r#"{"1":{"n":"Movie"}}"#
                } else {
                    assert!(request.starts_with("POST /json/state"));
                    assert!(request.contains(r#"{"on":false}"#));
                    r#"{"success":true}"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(response.as_bytes()).await.expect("write");
            }
        });
        let config = WledConfig::default();
        let device = WledDeviceConfig {
            base_url: format!("http://{address}"),
            ..WledDeviceConfig::default()
        };
        let client = WledClient::new(&device, &config).expect("client");
        let snapshot = client.snapshot().await.expect("snapshot");
        assert_eq!(snapshot.effects, ["Solid", "Breathe"]);
        assert_eq!(snapshot.presets, [(1, "Movie".into())]);
        client
            .update(&serde_json::json!({"on":false}))
            .await
            .expect("update");
        server.await.expect("server");
    }
}
