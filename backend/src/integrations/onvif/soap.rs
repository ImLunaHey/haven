use super::security;
use anyhow::{Context, Result};
use reqwest::{Client, Url};

#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Clone)]
pub struct ServiceClient {
    client: Client,
    host: String,
    credentials: Option<Credentials>,
}

impl ServiceClient {
    pub fn new(
        device_service: &Url,
        credentials: Option<Credentials>,
        verify_tls: bool,
        timeout_seconds: u64,
    ) -> Result<Self> {
        let host = device_service
            .host_str()
            .context("ONVIF device service has no host")?
            .to_owned();
        let client = Client::builder()
            .danger_accept_invalid_certs(!verify_tls)
            .connect_timeout(std::time::Duration::from_secs(timeout_seconds.clamp(1, 30)))
            .timeout(std::time::Duration::from_secs(timeout_seconds.clamp(1, 30)))
            .build()?;
        Ok(Self {
            client,
            host,
            credentials,
        })
    }

    pub async fn action(&self, endpoint: &Url, action: &str, body: &str) -> Result<String> {
        self.validate_endpoint(endpoint)?;
        anyhow::ensure!(action.len() <= 512, "ONVIF SOAP action is too long");
        anyhow::ensure!(body.len() <= 64 * 1024, "ONVIF SOAP request is too large");
        let envelope = envelope(endpoint, action, body, self.credentials.as_ref());
        let response = self
            .client
            .post(endpoint.clone())
            .header(
                "content-type",
                format!("application/soap+xml; charset=utf-8; action=\"{action}\""),
            )
            .body(envelope)
            .send()
            .await?;
        anyhow::ensure!(
            response.status().is_success(),
            "ONVIF SOAP returned {}",
            response.status()
        );
        let bytes = response.bytes().await?;
        anyhow::ensure!(
            bytes.len() <= 2 * 1024 * 1024,
            "ONVIF SOAP response is too large"
        );
        String::from_utf8(bytes.to_vec()).context("ONVIF SOAP response is not UTF-8")
    }

    pub fn endpoint(&self, value: &str) -> Result<Url> {
        let endpoint = Url::parse(value).context("invalid ONVIF service URL")?;
        self.validate_endpoint(&endpoint)?;
        Ok(endpoint)
    }

    fn validate_endpoint(&self, endpoint: &Url) -> Result<()> {
        anyhow::ensure!(
            matches!(endpoint.scheme(), "http" | "https")
                && endpoint.host_str() == Some(self.host.as_str()),
            "ONVIF service endpoint escaped the configured camera host"
        );
        Ok(())
    }
}

fn envelope(endpoint: &Url, action: &str, body: &str, credentials: Option<&Credentials>) -> String {
    let security = credentials.map_or_else(String::new, |credentials| {
        security::username_token(&credentials.username, &credentials.password)
    });
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\" xmlns:a=\"http://www.w3.org/2005/08/addressing\"><s:Header><a:Action s:mustUnderstand=\"1\">{}</a:Action><a:To s:mustUnderstand=\"1\">{}</a:To>{security}</s:Header><s:Body>{body}</s:Body></s:Envelope>",
        quick_xml::escape::escape(action),
        quick_xml::escape::escape(endpoint.as_str()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn sends_authenticated_soap_and_bounds_service_origins() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let endpoint =
            Url::parse(&format!("http://{address}/onvif/device_service")).expect("endpoint");
        let exchange = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            loop {
                let length = stream.read(&mut buffer).await.expect("read");
                if length == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..length]);
                if request
                    .windows(b"</s:Envelope>".len())
                    .any(|value| value == b"</s:Envelope>")
                {
                    break;
                }
            }
            let body = "<s:Envelope xmlns:s=\"urn:soap\"><s:Body><GetDeviceInformationResponse /></s:Body></s:Envelope>";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream
                .write_all(response.as_bytes())
                .await
                .expect("response");
            String::from_utf8(request).expect("request")
        });
        let client = ServiceClient::new(
            &endpoint,
            Some(Credentials {
                username: "camera".into(),
                password: "secret".into(),
            }),
            true,
            2,
        )
        .expect("client");
        client
            .action(
                &endpoint,
                "urn:onvif:GetDeviceInformation",
                "<GetDeviceInformation />",
            )
            .await
            .expect("action");
        let request = exchange.await.expect("exchange");
        assert!(request.contains("PasswordDigest"));
        assert!(!request.contains(">secret<"));
        let escaped = Url::parse("http://127.0.0.2/private").expect("escaped");
        assert!(
            client
                .action(&escaped, "urn:test", "<Test />")
                .await
                .is_err()
        );
    }
}
