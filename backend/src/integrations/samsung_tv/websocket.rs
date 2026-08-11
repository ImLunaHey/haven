use super::{SamsungTvApp, SamsungTvDevice};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use futures::{SinkExt, StreamExt};
use native_tls::TlsConnector;
use serde_json::{Value, json};
use std::time::Duration;
use tokio_tungstenite::{Connector, connect_async_tls_with_config, tungstenite::Message};

pub(super) struct Authorization {
    pub token: String,
    pub apps: Vec<SamsungTvApp>,
}

pub(super) async fn authorize_and_read_apps(
    device: &SamsungTvDevice,
    token: Option<&str>,
    timeout_seconds: u64,
) -> Result<Authorization> {
    let url = endpoint(device, token)?;
    let connector = if device.port == 8002 {
        Some(Connector::NativeTls(
            TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .context("could not create Samsung TV TLS connector")?,
        ))
    } else {
        None
    };
    let (mut socket, _) = tokio::time::timeout(
        Duration::from_secs(timeout_seconds),
        connect_async_tls_with_config(url.as_str(), None, false, connector),
    )
    .await
    .context("Samsung TV authorization timed out")??;
    let connected = receive_event(&mut socket, timeout_seconds, "ms.channel.connect").await?;
    let returned_token = connected
        .pointer("/data/token")
        .and_then(Value::as_str)
        .or(token)
        .filter(|value| !value.is_empty())
        .context("Samsung TV did not return an authorization token")?
        .to_owned();
    socket
        .send(Message::Text(
            json!({
                "method": "ms.channel.emit",
                "params": { "event": "ed.installedApp.get", "to": "host" }
            })
            .to_string()
            .into(),
        ))
        .await?;
    let apps = match receive_event(&mut socket, 3, "ed.installedApp.get").await {
        Ok(event) => parse_apps(&event),
        Err(_) => Vec::new(),
    };
    let _ = socket.close(None).await;
    Ok(Authorization {
        token: returned_token,
        apps,
    })
}

pub(super) async fn send_keys(
    device: &SamsungTvDevice,
    token: &str,
    keys: &[(&str, KeyMode, u64)],
    timeout_seconds: u64,
) -> Result<String> {
    let url = endpoint(device, Some(token))?;
    let connector = if device.port == 8002 {
        Some(Connector::NativeTls(
            TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()?,
        ))
    } else {
        None
    };
    let (mut socket, _) = tokio::time::timeout(
        Duration::from_secs(timeout_seconds),
        connect_async_tls_with_config(url.as_str(), None, false, connector),
    )
    .await
    .context("Samsung TV command connection timed out")??;
    let connected = receive_event(&mut socket, timeout_seconds, "ms.channel.connect").await?;
    let returned_token = connected
        .pointer("/data/token")
        .and_then(Value::as_str)
        .unwrap_or(token)
        .to_owned();
    for (key, mode, delay_after_ms) in keys {
        socket.send(remote_key(key, *mode)).await?;
        if *delay_after_ms > 0 {
            tokio::time::sleep(Duration::from_millis(*delay_after_ms)).await;
        }
    }
    let _ = socket.close(None).await;
    Ok(returned_token)
}

pub(super) async fn launch_app(
    device: &SamsungTvDevice,
    token: &str,
    app_id: &str,
    timeout_seconds: u64,
) -> Result<String> {
    ensure!(
        !app_id.is_empty() && app_id.len() <= 128,
        "invalid Samsung TV application id"
    );
    let url = endpoint(device, Some(token))?;
    let connector = if device.port == 8002 {
        Some(Connector::NativeTls(
            TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()?,
        ))
    } else {
        None
    };
    let (mut socket, _) = tokio::time::timeout(
        Duration::from_secs(timeout_seconds),
        connect_async_tls_with_config(url.as_str(), None, false, connector),
    )
    .await
    .context("Samsung TV application connection timed out")??;
    let connected = receive_event(&mut socket, timeout_seconds, "ms.channel.connect").await?;
    let returned_token = connected
        .pointer("/data/token")
        .and_then(Value::as_str)
        .unwrap_or(token)
        .to_owned();
    socket
        .send(Message::Text(
            json!({
                "method": "ms.channel.emit",
                "params": {
                    "event": "ed.apps.launch",
                    "to": "host",
                    "data": { "action_type": "DEEP_LINK", "appId": app_id, "metaTag": "" }
                }
            })
            .to_string()
            .into(),
        ))
        .await?;
    let _ = socket.close(None).await;
    Ok(returned_token)
}

#[derive(Debug, Clone, Copy)]
pub(super) enum KeyMode {
    Click,
    Press,
    Release,
}

fn remote_key(key: &str, mode: KeyMode) -> Message {
    let command = match mode {
        KeyMode::Click => "Click",
        KeyMode::Press => "Press",
        KeyMode::Release => "Release",
    };
    Message::Text(
        json!({
            "method": "ms.remote.control",
            "params": {
                "Cmd": command,
                "DataOfCmd": key,
                "Option": "false",
                "TypeOfRemote": "SendRemoteKey"
            }
        })
        .to_string()
        .into(),
    )
}

async fn receive_event<S>(
    socket: &mut tokio_tungstenite::WebSocketStream<S>,
    timeout_seconds: u64,
    expected: &str,
) -> Result<Value>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let deadline = tokio::time::Instant::now() + Duration::from_secs(timeout_seconds);
    loop {
        let message = tokio::time::timeout_at(deadline, socket.next())
            .await
            .context("Samsung TV response timed out")?
            .context("Samsung TV closed the connection")??;
        let Message::Text(text) = message else {
            continue;
        };
        ensure!(text.len() <= 512 * 1024, "Samsung TV event is too large");
        let event: Value = serde_json::from_str(&text)?;
        let kind = event
            .get("event")
            .and_then(Value::as_str)
            .unwrap_or_default();
        ensure!(
            kind != "ms.channel.unauthorized",
            "Samsung TV authorization was denied"
        );
        ensure!(kind != "ms.error", "Samsung TV returned an error event");
        if kind == expected {
            return Ok(event);
        }
    }
}

fn endpoint(device: &SamsungTvDevice, token: Option<&str>) -> Result<reqwest::Url> {
    let scheme = if device.port == 8002 { "wss" } else { "ws" };
    let mut url = reqwest::Url::parse(&format!(
        "{scheme}://{}:{}/api/v2/channels/samsung.remote.control",
        device.host, device.port
    ))?;
    url.query_pairs_mut()
        .append_pair("name", &STANDARD.encode("Haven"));
    if device.port == 8002 {
        if let Some(token) = token {
            url.query_pairs_mut().append_pair("token", token);
        }
    }
    Ok(url)
}

fn parse_apps(event: &Value) -> Vec<SamsungTvApp> {
    let mut apps = event
        .pointer("/data/data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|app| {
            let id = app.get("appId")?.as_str()?.trim();
            let name = app.get("name")?.as_str()?.trim();
            (!id.is_empty() && !name.is_empty()).then(|| SamsungTvApp {
                id: id.to_owned(),
                name: name.to_owned(),
            })
        })
        .collect::<Vec<_>>();
    apps.sort_by(|left, right| left.name.cmp(&right.name));
    apps.dedup_by(|left, right| left.id == right.id);
    apps
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio_tungstenite::{
        accept_hdr_async,
        tungstenite::handshake::server::{Request, Response},
    };

    fn device(port: u16) -> SamsungTvDevice {
        SamsungTvDevice {
            id: "tv".into(),
            name: "TV".into(),
            host: "127.0.0.1".into(),
            port,
            mac: None,
            model: None,
            software_version: None,
            network_type: None,
            resolution: None,
            frame_tv: false,
            power_on: true,
            authorized: false,
            apps: vec![],
        }
    }

    #[tokio::test]
    async fn authorization_captures_token_and_installed_apps() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let port = listener.local_addr().expect("address").port();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut socket = accept_hdr_async(stream, |request: &Request, response: Response| {
                assert!(
                    request
                        .uri()
                        .query()
                        .expect("query")
                        .contains("name=SGF2ZW4%3D")
                );
                Ok(response)
            })
            .await
            .expect("websocket");
            socket
                .send(Message::Text(
                    r#"{"event":"ms.channel.connect","data":{"token":"token-1"}}"#.into(),
                ))
                .await
                .expect("connect");
            let command = socket.next().await.expect("command").expect("frame");
            assert!(
                command
                    .to_text()
                    .expect("text")
                    .contains("ed.installedApp.get")
            );
            socket.send(Message::Text(r#"{"event":"ed.installedApp.get","data":{"data":[{"appId":"netflix","name":"Netflix"}]}}"#.into())).await.expect("apps");
        });
        let result = authorize_and_read_apps(&device(port), None, 2)
            .await
            .expect("authorize");
        assert_eq!(result.token, "token-1");
        assert_eq!(result.apps[0].name, "Netflix");
        server.await.expect("server");
    }

    #[test]
    fn application_catalogue_is_bounded_to_named_identified_entries() {
        let event = json!({"data":{"data":[
            {"appId":"one","name":"One"}, {"appId":"","name":"Missing"}, {"name":"No id"}
        ]}});
        assert_eq!(
            parse_apps(&event),
            vec![SamsungTvApp {
                id: "one".into(),
                name: "One".into()
            }]
        );
    }
}
