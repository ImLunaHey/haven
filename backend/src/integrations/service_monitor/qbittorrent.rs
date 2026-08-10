use anyhow::{Context, Result, bail};
use reqwest::Client;

use crate::{config::ServiceTargetConfig, domain::CapabilityKind};

use super::{
    ServiceSample,
    capabilities::{boolean, text},
    metadata::{domain, manufacturer, model},
    urls::endpoint,
};

pub(super) async fn poll(client: &Client, target: &ServiceTargetConfig) -> Result<ServiceSample> {
    let login = client
        .post(endpoint(target, "api/v2/auth/login")?)
        .form(&[
            ("username", target.username.trim()),
            ("password", target.password.trim()),
        ])
        .send()
        .await
        .context("qBittorrent login failed")?
        .error_for_status()
        .context("qBittorrent rejected login")?;
    let login_body = login
        .text()
        .await
        .context("invalid qBittorrent login response")?;
    if !login_body.trim().eq_ignore_ascii_case("ok.") {
        bail!("qBittorrent rejected credentials");
    }

    let version = client
        .get(endpoint(target, "api/v2/app/version")?)
        .send()
        .await
        .context("qBittorrent version request failed")?
        .error_for_status()
        .context("qBittorrent version request was rejected")?
        .text()
        .await
        .context("invalid qBittorrent version response")?;
    if version.len() > 128 {
        bail!("qBittorrent version response was too large");
    }

    Ok(ServiceSample {
        protocol: domain(target.kind),
        manufacturer: manufacturer(target.kind),
        model: model(target.kind),
        observations: vec![
            boolean(CapabilityKind::Connectivity, true),
            text(CapabilityKind::Text, version.trim().to_owned()),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ServiceKind, ServiceTargetConfig};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[tokio::test]
    async fn login_session_precedes_version_poll() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut login, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = login.read(&mut request).await.unwrap();
            let request_text = String::from_utf8_lossy(&request[..length]);
            assert!(request_text.starts_with("POST /api/v2/auth/login HTTP/1.1"));
            login
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nSet-Cookie: SID=test; Path=/\r\nContent-Length: 3\r\n\r\nOk.")
                .await
                .unwrap();

            let (mut version, _) = listener.accept().await.unwrap();
            let length = version.read(&mut request).await.unwrap();
            let request_text = String::from_utf8_lossy(&request[..length]);
            assert!(request_text.starts_with("GET /api/v2/app/version HTTP/1.1"));
            assert!(request_text.contains("SID=test"));
            version
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nv5.0.1")
                .await
                .unwrap();
        });

        let target = ServiceTargetConfig {
            id: "qbittorrent".into(),
            name: "qBittorrent".into(),
            kind: ServiceKind::Qbittorrent,
            base_url: format!("http://{address}"),
            token: String::new(),
            username: "haven".into(),
            password: "secret".into(),
        };
        let client = Client::builder().cookie_store(true).build().unwrap();
        let sample = poll(&client, &target).await.unwrap();
        assert_eq!(sample.protocol, "qbittorrent");
        assert_eq!(sample.observations.len(), 2);
        server.await.unwrap();
    }
}
