use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn client() -> Client {
    Client::new(
        &ReolinkHostConfig {
            host: "camera.local".into(),
            port: 80,
            username: "haven".into(),
            password: "private".into(),
            ..ReolinkHostConfig::default()
        },
        2,
    )
    .expect("client")
}

#[test]
fn accepts_only_origin_locked_rtsp_urls_and_strips_credentials() {
    assert_eq!(
        client().private_stream_url("rtsp://admin:secret@camera.local:554/live"),
        Some("rtsp://camera.local:554/live".into())
    );
    assert!(
        client()
            .private_stream_url("rtsp://10.0.0.99/live")
            .is_none()
    );
    assert!(
        client()
            .private_stream_url("https://camera.local/live")
            .is_none()
    );
}

#[test]
fn identifies_expired_session_responses() {
    assert!(authentication_failed(&[
        json!({"code":1,"error":{"rspCode":-6,"detail":"please login first"}})
    ]));
    assert!(!authentication_failed(&[
        json!({"cmd":"GetDevInfo","code":0,"value":{}})
    ]));
}

#[tokio::test]
async fn reuses_leased_sessions_and_recovers_once_after_expiry() {
    let (host, port) = scripted_server(vec![
        r#"[{"cmd":"Login","code":0,"value":{"Token":{"name":"first","leaseTime":3600}}}]"#,
        r#"[{"cmd":"GetDevInfo","code":1,"error":{"rspCode":-6,"detail":"please login first"}}]"#,
        r#"[{"cmd":"Login","code":0,"value":{"Token":{"name":"second","leaseTime":3600}}}]"#,
        r#"[{"cmd":"GetDevInfo","code":0,"value":{"DevInfo":{"name":"Camera"}}}]"#,
        r#"[{"cmd":"GetTime","code":0,"value":{"Time":{"year":2026}}}]"#,
    ])
    .await;
    let client = Client::new(
        &ReolinkHostConfig {
            host,
            port,
            username: "haven".into(),
            password: "private".into(),
            ..ReolinkHostConfig::default()
        },
        2,
    )
    .expect("client");
    let first = client
        .batch(vec![json!({"cmd":"GetDevInfo","action":0,"param":{}})])
        .await
        .expect("retry");
    assert_eq!(
        first[0]
            .pointer("/value/DevInfo/name")
            .and_then(Value::as_str),
        Some("Camera")
    );
    let second = client
        .batch(vec![json!({"cmd":"GetTime","action":0,"param":{}})])
        .await
        .expect("leased session");
    assert_eq!(
        second[0]
            .pointer("/value/Time/year")
            .and_then(Value::as_u64),
        Some(2026)
    );
}

async fn scripted_server(responses: Vec<&'static str>) -> (String, u16) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        for response in responses {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            loop {
                let read = stream.read(&mut buffer).await.expect("read");
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                let Some(header_end) = request.windows(4).position(|part| part == b"\r\n\r\n")
                else {
                    continue;
                };
                let headers = String::from_utf8_lossy(&request[..header_end]);
                let content_length = headers
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(str::trim)
                            .and_then(|value| value.parse::<usize>().ok())
                    })
                    .unwrap_or_default();
                if request.len() >= header_end + 4 + content_length {
                    break;
                }
            }
            let reply = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{response}",
                response.len()
            );
            stream.write_all(reply.as_bytes()).await.expect("write");
        }
    });
    (address.ip().to_string(), address.port())
}
