use crate::config::GenericCameraTargetConfig;
use anyhow::{Context, Result, ensure};
use digest_auth::AuthContext;
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url, header};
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
    } else if !target.username.is_empty() && !target.digest_auth {
        request.basic_auth(&target.username, Some(&target.password))
    } else {
        request
    }
}

async fn send_get(
    client: &Client,
    url: &str,
    accept: &str,
    target: &GenericCameraTargetConfig,
) -> Result<Response> {
    let response = authenticate(client.get(url).header(header::ACCEPT, accept), target)
        .send()
        .await
        .context("generic camera request failed")?;
    let response = if response.status() == StatusCode::UNAUTHORIZED && target.digest_auth {
        retry_with_digest(client, url, accept, target, response).await?
    } else {
        response
    };
    response
        .error_for_status()
        .context("generic camera returned an error response")
}

async fn retry_with_digest(
    client: &Client,
    url: &str,
    accept: &str,
    target: &GenericCameraTargetConfig,
    response: Response,
) -> Result<Response> {
    let challenge = response
        .headers()
        .get_all(header::WWW_AUTHENTICATE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.trim_start().starts_with("Digest "))
        .context("camera requested digest authentication without a valid challenge")?;
    let parsed_url = Url::parse(url).context("camera URL is invalid")?;
    let request_uri = match parsed_url.query() {
        Some(query) => format!("{}?{query}", parsed_url.path()),
        None => parsed_url.path().to_owned(),
    };
    let mut prompt = digest_auth::parse(challenge).context("camera digest challenge is invalid")?;
    let authorization = prompt
        .respond(&AuthContext::new(
            &target.username,
            &target.password,
            &request_uri,
        ))
        .context("camera digest response could not be generated")?
        .to_string();
    authenticate(client.get(url).header(header::ACCEPT, accept), target)
        .header(header::AUTHORIZATION, authorization)
        .send()
        .await
        .context("authenticated generic camera request failed")
}

pub async fn request_snapshot(target: &GenericCameraTargetConfig) -> Result<Response> {
    ensure!(
        !target.snapshot_url.is_empty(),
        "camera has no snapshot URL"
    );
    let client = client(target, false)?;
    let response = send_get(&client, &target.snapshot_url, "image/*", target).await?;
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
    let client = client(target, true)?;
    let response = send_get(
        &client,
        &target.stream_url,
        "multipart/x-mixed-replace",
        target,
    )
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

    async fn serve_digest() -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind digest camera");
        let address = listener.local_addr().expect("digest camera address");
        let server = tokio::spawn(async move {
            let (mut first, _) = listener.accept().await.expect("initial request");
            let mut initial = [0; 2048];
            let _ = first
                .read(&mut initial)
                .await
                .expect("read initial request");
            first
                .write_all(b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Digest realm=\"camera\", nonce=\"abcdef\", qop=\"auth\", algorithm=SHA-256\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await
                .expect("write challenge");
            let (mut second, _) = listener.accept().await.expect("digest request");
            let mut request = vec![0; 4096];
            let length = second
                .read(&mut request)
                .await
                .expect("read digest request");
            second
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: 4\r\nConnection: close\r\n\r\nJPEG")
                .await
                .expect("write image");
            String::from_utf8_lossy(&request[..length]).into_owned()
        });
        (format!("http://{address}/snapshot.jpg?channel=1"), server)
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
    async fn answers_rfc_7616_digest_challenges() {
        let (url, server) = serve_digest().await;
        let target = GenericCameraTargetConfig {
            snapshot_url: url,
            username: "camera-user".into(),
            password: "camera-pass".into(),
            digest_auth: true,
            ..GenericCameraTargetConfig::default()
        };
        let response = request_snapshot(&target)
            .await
            .expect("digest image response");
        assert_eq!(
            response.bytes().await.expect("image body"),
            b"JPEG".as_slice()
        );
        let request = server.await.expect("digest camera server");
        assert!(request.contains("authorization: Digest username=\"camera-user\""));
        assert!(request.contains("uri=\"/snapshot.jpg?channel=1\""));
        assert!(request.contains("algorithm=SHA-256"));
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
