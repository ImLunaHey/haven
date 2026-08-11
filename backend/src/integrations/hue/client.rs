use super::HueSnapshot;
use crate::config::{HueBridgeConfig, HueConfig};
use anyhow::{Context, Result, ensure};
use reqwest::{Client, Response, Url};
use serde_json::{Value, json};

const MAX_RESPONSE_BYTES: usize = 4 * 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HueRegistration {
    pub app_key: String,
    pub client_key: String,
}

#[derive(Clone)]
pub struct HueClient {
    client: Client,
    base_url: Url,
    app_key: String,
    timeout: std::time::Duration,
}

impl HueClient {
    pub fn new(bridge: &HueBridgeConfig, config: &HueConfig) -> Result<Self> {
        Ok(Self {
            client: build_client(bridge.verify_tls, config.timeout_seconds)?,
            base_url: root_url(&bridge.base_url)?,
            app_key: bridge.app_key.clone(),
            timeout: std::time::Duration::from_secs(config.timeout_seconds),
        })
    }

    pub async fn register(
        base_url: &str,
        verify_tls: bool,
        timeout_seconds: u64,
    ) -> Result<HueRegistration> {
        let client = build_client(verify_tls, timeout_seconds)?;
        let endpoint = root_url(base_url)?
            .join("api")
            .context("could not build Hue registration endpoint")?;
        let value = bounded_json(
            client
                .post(endpoint)
                .timeout(std::time::Duration::from_secs(timeout_seconds))
                .json(&json!({"devicetype":"haven#local-home","generateclientkey":true}))
                .send()
                .await
                .context("Hue registration request failed")?,
        )
        .await?;
        let result = value
            .as_array()
            .and_then(|items| items.first())
            .context("Hue registration returned no result")?;
        if let Some(error) = result.get("error") {
            let description = error
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("press the Hue bridge button and try again");
            anyhow::bail!("{description}");
        }
        let success = result
            .get("success")
            .context("Hue registration response was malformed")?;
        Ok(HueRegistration {
            app_key: success
                .get("username")
                .and_then(Value::as_str)
                .context("Hue registration omitted the application key")?
                .into(),
            client_key: success
                .get("clientkey")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .into(),
        })
    }

    pub async fn snapshot(&self) -> Result<HueSnapshot> {
        let value = bounded_json(
            self.auth(self.client.get(self.endpoint("clip/v2/resource")?))
                .timeout(self.timeout)
                .send()
                .await
                .context("Hue resource request failed")?,
        )
        .await?;
        let resources = value
            .get("data")
            .and_then(Value::as_array)
            .context("Hue resource response omitted data")?
            .clone();
        Ok(HueSnapshot { resources })
    }

    pub async fn update(&self, resource_type: &str, id: &str, payload: &Value) -> Result<()> {
        let path = format!("clip/v2/resource/{resource_type}/{id}");
        let value = bounded_json(
            self.auth(self.client.put(self.endpoint(&path)?).json(payload))
                .timeout(self.timeout)
                .send()
                .await
                .context("Hue command failed")?,
        )
        .await?;
        ensure!(
            value
                .get("errors")
                .and_then(Value::as_array)
                .is_none_or(Vec::is_empty),
            "Hue rejected the command"
        );
        Ok(())
    }

    pub async fn events(&self) -> Result<Response> {
        self.auth(
            self.client
                .get(self.endpoint("eventstream/clip/v2")?)
                .header(reqwest::header::ACCEPT, "text/event-stream"),
        )
        .send()
        .await
        .context("Hue event stream request failed")?
        .error_for_status()
        .context("Hue event stream returned an error")
    }

    fn auth(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request.header("hue-application-key", &self.app_key)
    }
    fn endpoint(&self, path: &str) -> Result<Url> {
        self.base_url
            .join(path)
            .context("could not build Hue endpoint")
    }
}

fn build_client(verify_tls: bool, timeout_seconds: u64) -> Result<Client> {
    Client::builder()
        .danger_accept_invalid_certs(!verify_tls)
        .connect_timeout(std::time::Duration::from_secs(timeout_seconds))
        .user_agent("Haven Hue integration")
        .build()
        .context("could not create Hue HTTP client")
}

fn root_url(base_url: &str) -> Result<Url> {
    Url::parse(&format!("{}/", base_url.trim_end_matches('/'))).context("invalid Hue bridge URL")
}

async fn bounded_json(response: Response) -> Result<Value> {
    let response = response
        .error_for_status()
        .context("Hue returned an error response")?;
    ensure!(
        response
            .content_length()
            .is_none_or(|size| size <= MAX_RESPONSE_BYTES as u64),
        "Hue response exceeded four MiB"
    );
    let bytes = response
        .bytes()
        .await
        .context("could not read Hue response")?;
    ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "Hue response exceeded four MiB"
    );
    serde_json::from_slice(&bytes).context("Hue response was not valid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[tokio::test]
    async fn registers_after_the_bridge_button_is_pressed() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = vec![0_u8; 2048];
            let read = stream.read(&mut request).await.expect("read");
            assert!(String::from_utf8_lossy(&request[..read]).starts_with("POST /api"));
            let body = r#"[{"success":{"username":"app-key","clientkey":"client-key"}}]"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.expect("write");
        });
        let registration = HueClient::register(&format!("http://{address}"), true, 5)
            .await
            .expect("registration");
        assert_eq!(
            registration,
            HueRegistration {
                app_key: "app-key".into(),
                client_key: "client-key".into()
            }
        );
        server.await.expect("server");
    }
}
