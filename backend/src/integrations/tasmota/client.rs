use crate::config::{TasmotaConfig, TasmotaDeviceConfig};
use anyhow::{Context, Result, ensure};
use reqwest::Client;
use serde_json::Value;

const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;

#[derive(Clone)]
pub struct TasmotaClient {
    client: Client,
    endpoint: String,
    username: String,
    password: String,
}

impl TasmotaClient {
    pub fn new(device: &TasmotaDeviceConfig, config: &TasmotaConfig) -> Result<Self> {
        Ok(Self {
            client: Client::builder()
                .danger_accept_invalid_certs(!device.verify_tls)
                .timeout(std::time::Duration::from_secs(config.timeout_seconds))
                .user_agent("Haven Tasmota integration")
                .build()
                .context("could not create Tasmota HTTP client")?,
            endpoint: format!("{}/cm", device.base_url.trim_end_matches('/')),
            username: device.username.clone(),
            password: device.password.clone(),
        })
    }

    pub async fn call(&self, command: &str) -> Result<Value> {
        let mut query = vec![("cmnd", command)];
        if !self.username.is_empty() {
            query.push(("user", &self.username));
        }
        if !self.password.is_empty() {
            query.push(("password", &self.password));
        }
        let response = self
            .client
            .get(&self.endpoint)
            .query(&query)
            .send()
            .await
            .context("Tasmota HTTP command failed")?
            .error_for_status()
            .context("Tasmota returned an error response")?;
        ensure!(
            response
                .content_length()
                .is_none_or(|size| size <= MAX_RESPONSE_BYTES as u64),
            "Tasmota response exceeded two MiB"
        );
        let bytes = response
            .bytes()
            .await
            .context("could not read Tasmota response")?;
        ensure!(
            bytes.len() <= MAX_RESPONSE_BYTES,
            "Tasmota response exceeded two MiB"
        );
        serde_json::from_slice(&bytes).context("Tasmota response was not valid JSON")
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
    async fn sends_encoded_commands_with_backend_only_credentials() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = vec![0_u8; 2048];
            let read = stream.read(&mut request).await.expect("read");
            let request = String::from_utf8_lossy(&request[..read]);
            assert!(request.contains("cmnd=Power1+ON"));
            assert!(request.contains("user=admin"));
            assert!(request.contains("password=secret"));
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 14\r\n\r\n{\"POWER\":\"ON\"}").await.expect("write");
        });
        let config = TasmotaConfig::default();
        let device = TasmotaDeviceConfig {
            base_url: format!("http://{address}"),
            username: "admin".into(),
            password: "secret".into(),
            ..TasmotaDeviceConfig::default()
        };
        let value = TasmotaClient::new(&device, &config)
            .expect("client")
            .call("Power1 ON")
            .await
            .expect("command");
        assert_eq!(value["POWER"], "ON");
        server.await.expect("server");
    }
}
