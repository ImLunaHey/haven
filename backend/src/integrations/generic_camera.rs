use crate::config::GenericCameraTargetConfig;
use anyhow::{Context, Result, ensure};
use reqwest::{Client, Response, header};

pub fn camera_id(id: &str) -> String {
    format!("generic:{id}")
}

pub fn client(target: &GenericCameraTargetConfig) -> Result<Client> {
    Client::builder()
        .danger_accept_invalid_certs(!target.verify_tls)
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("Haven generic camera")
        .build()
        .context("could not create generic camera client")
}

pub async fn request_snapshot(target: &GenericCameraTargetConfig) -> Result<Response> {
    let client = client(target)?;
    let mut request = client
        .get(&target.snapshot_url)
        .header(header::ACCEPT, "image/*");
    for (name, value) in &target.headers {
        request = request.header(name, value);
    }
    if !target.bearer_token.is_empty() {
        request = request.bearer_auth(&target.bearer_token);
    } else if !target.username.is_empty() {
        request = request.basic_auth(&target.username, Some(&target.password));
    }
    let response = request
        .send()
        .await
        .context("generic camera request failed")?
        .error_for_status()
        .context("generic camera returned an error response")?;
    ensure!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.to_ascii_lowercase().starts_with("image/")),
        "generic camera did not return an image"
    );
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[test]
    fn camera_ids_do_not_expose_snapshot_urls() {
        assert_eq!(camera_id("front-door"), "generic:front-door");
    }

    #[test]
    fn builds_clients_for_strict_and_local_tls() {
        let strict = GenericCameraTargetConfig::default();
        assert!(client(&strict).is_ok());
        let local = GenericCameraTargetConfig {
            verify_tls: false,
            ..GenericCameraTargetConfig::default()
        };
        assert!(client(&local).is_ok());
    }

    #[tokio::test]
    async fn proxies_an_authenticated_image_without_exposing_credentials() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test camera");
        let address = listener.local_addr().expect("test camera address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("camera request");
            let mut request = vec![0; 2048];
            let length = stream.read(&mut request).await.expect("read request");
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.contains("authorization: Basic dXNlcjpwYXNz"));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: 4\r\nConnection: close\r\n\r\nJPEG")
                .await
                .expect("write image");
        });
        let target = GenericCameraTargetConfig {
            id: "hallway".into(),
            snapshot_url: format!("http://{address}/snapshot.jpg"),
            username: "user".into(),
            password: "pass".into(),
            ..GenericCameraTargetConfig::default()
        };
        let response = request_snapshot(&target).await.expect("image response");
        assert_eq!(
            response.bytes().await.expect("image body"),
            b"JPEG".as_slice()
        );
        server.await.expect("test camera server");
    }

    #[tokio::test]
    async fn rejects_non_image_responses() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test camera");
        let address = listener.local_addr().expect("test camera address");
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("camera request");
            let mut request = [0; 1024];
            let _ = stream.read(&mut request).await;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno")
                .await
                .expect("write response");
        });
        let target = GenericCameraTargetConfig {
            snapshot_url: format!("http://{address}/snapshot"),
            ..GenericCameraTargetConfig::default()
        };
        let error = request_snapshot(&target)
            .await
            .expect_err("non-images must be rejected");
        assert!(error.to_string().contains("did not return an image"));
    }
}
