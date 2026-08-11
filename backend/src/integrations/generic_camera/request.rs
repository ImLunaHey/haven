use crate::config::GenericCameraTargetConfig;
use anyhow::{Context, Result, ensure};
use reqwest::{Client, RequestBuilder, Response, header};
use std::time::Duration;

fn client(target: &GenericCameraTargetConfig, streaming: bool) -> Result<Client> {
    let mut builder = Client::builder()
        .danger_accept_invalid_certs(!target.verify_tls)
        .connect_timeout(Duration::from_secs(10))
        .user_agent("Haven generic camera");
    if !streaming {
        builder = builder.timeout(Duration::from_secs(10));
    }
    builder
        .build()
        .context("could not create generic camera client")
}

fn authenticate(mut request: RequestBuilder, target: &GenericCameraTargetConfig) -> RequestBuilder {
    for (name, value) in &target.headers {
        request = request.header(name, value);
    }
    if !target.bearer_token.is_empty() {
        request.bearer_auth(&target.bearer_token)
    } else if !target.username.is_empty() {
        request.basic_auth(&target.username, Some(&target.password))
    } else {
        request
    }
}

async fn send(request: RequestBuilder) -> Result<Response> {
    request
        .send()
        .await
        .context("generic camera request failed")?
        .error_for_status()
        .context("generic camera returned an error response")
}

pub async fn request_snapshot(target: &GenericCameraTargetConfig) -> Result<Response> {
    ensure!(
        !target.snapshot_url.is_empty(),
        "camera has no snapshot URL"
    );
    let response = send(authenticate(
        client(target, false)?
            .get(&target.snapshot_url)
            .header(header::ACCEPT, "image/*"),
        target,
    ))
    .await?;
    ensure!(
        content_type(&response).starts_with("image/"),
        "generic camera did not return an image"
    );
    Ok(response)
}

pub async fn request_stream(target: &GenericCameraTargetConfig) -> Result<Response> {
    ensure!(
        !target.stream_url.is_empty(),
        "camera has no MJPEG stream URL"
    );
    let response = send(authenticate(
        client(target, true)?
            .get(&target.stream_url)
            .header(header::ACCEPT, "multipart/x-mixed-replace"),
        target,
    ))
    .await?;
    ensure!(
        content_type(&response).starts_with("multipart/x-mixed-replace"),
        "generic camera did not return an MJPEG stream"
    );
    Ok(response)
}

fn content_type(response: &Response) -> String {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[test]
    fn builds_clients_for_strict_and_local_tls() {
        assert!(client(&GenericCameraTargetConfig::default(), false).is_ok());
        let local = GenericCameraTargetConfig {
            verify_tls: false,
            ..GenericCameraTargetConfig::default()
        };
        assert!(client(&local, true).is_ok());
    }

    async fn serve_once(
        content_type: &'static str,
        body: &'static [u8],
    ) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test camera");
        let address = listener.local_addr().expect("test camera address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("camera request");
            let mut request = vec![0; 2048];
            let length = stream.read(&mut request).await.expect("read request");
            let request = String::from_utf8_lossy(&request[..length]).into_owned();
            let headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(headers.as_bytes())
                .await
                .expect("write headers");
            stream.write_all(body).await.expect("write body");
            request
        });
        (format!("http://{address}/camera"), server)
    }

    #[tokio::test]
    async fn proxies_an_authenticated_image_without_exposing_credentials() {
        let (url, server) = serve_once("image/jpeg", b"JPEG").await;
        let target = GenericCameraTargetConfig {
            snapshot_url: url,
            username: "user".into(),
            password: "pass".into(),
            ..GenericCameraTargetConfig::default()
        };
        let response = request_snapshot(&target).await.expect("image response");
        assert_eq!(
            response.bytes().await.expect("image body"),
            b"JPEG".as_slice()
        );
        assert!(
            server
                .await
                .expect("camera server")
                .contains("authorization: Basic dXNlcjpwYXNz")
        );
    }

    #[tokio::test]
    async fn accepts_authenticated_mjpeg_streams() {
        let (url, server) =
            serve_once("multipart/x-mixed-replace; boundary=frame", b"--frame").await;
        let target = GenericCameraTargetConfig {
            stream_url: url,
            bearer_token: "secret".into(),
            ..GenericCameraTargetConfig::default()
        };
        let response = request_stream(&target).await.expect("MJPEG response");
        assert_eq!(
            response.bytes().await.expect("stream body"),
            b"--frame".as_slice()
        );
        assert!(
            server
                .await
                .expect("camera server")
                .contains("authorization: Bearer secret")
        );
    }

    #[tokio::test]
    async fn rejects_unexpected_content_types() {
        let (url, _server) = serve_once("text/plain", b"no").await;
        let target = GenericCameraTargetConfig {
            snapshot_url: url,
            ..GenericCameraTargetConfig::default()
        };
        let error = request_snapshot(&target)
            .await
            .expect_err("non-images must be rejected");
        assert!(error.to_string().contains("did not return an image"));
    }
}
