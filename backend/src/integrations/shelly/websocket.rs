use super::rpc::websocket_auth;
use crate::config::ShellyDeviceConfig;
use anyhow::{Context, Result, bail};
use futures::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[derive(Debug)]
pub struct Notification {
    pub configured_id: String,
    pub params: Value,
}

pub async fn supervise_notifications(
    device: ShellyDeviceConfig,
    output: mpsc::UnboundedSender<Notification>,
) {
    loop {
        if let Err(error) = connect_and_receive(&device, &output).await {
            tracing::debug!(device = %device.id, %error, "Shelly WebSocket disconnected");
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn connect_and_receive(
    device: &ShellyDeviceConfig,
    output: &mpsc::UnboundedSender<Notification>,
) -> Result<()> {
    let url = websocket_url(&device.base_url)?;
    let (mut socket, _) = connect_async(&url)
        .await
        .context("could not connect to Shelly WebSocket")?;
    send_status_request(&mut socket, None).await?;
    while let Some(message) = socket.next().await {
        let message = message.context("Shelly WebSocket receive failed")?;
        let Message::Text(text) = message else {
            if matches!(message, Message::Close(_)) {
                break;
            }
            continue;
        };
        let frame: Value = serde_json::from_str(&text).context("invalid Shelly WebSocket frame")?;
        if let Some(challenge) = authentication_challenge(&frame) {
            anyhow::ensure!(
                !device.password.is_empty(),
                "Shelly WebSocket requires a password"
            );
            send_status_request(
                &mut socket,
                Some(websocket_auth(challenge, &device.password)?),
            )
            .await?;
            continue;
        }
        if frame
            .get("method")
            .and_then(Value::as_str)
            .is_some_and(|method| matches!(method, "NotifyStatus" | "NotifyFullStatus"))
            && let Some(params) = frame.get("params")
            && output
                .send(Notification {
                    configured_id: device.id.clone(),
                    params: params.clone(),
                })
                .is_err()
        {
            break;
        }
        if frame.get("method").and_then(Value::as_str) == Some("NotifyEvent")
            && let Some(params) = event_status(frame.get("params"))
            && output
                .send(Notification {
                    configured_id: device.id.clone(),
                    params,
                })
                .is_err()
        {
            break;
        }
    }
    Ok(())
}

async fn send_status_request<S>(socket: &mut S, auth: Option<Value>) -> Result<()>
where
    S: futures::Sink<Message> + Unpin,
    S::Error: std::fmt::Display,
{
    let mut request = json!({"id": 1, "src": "haven", "method": "Shelly.GetStatus"});
    if let Some(auth) = auth {
        request["auth"] = auth;
    }
    socket
        .send(Message::Text(request.to_string().into()))
        .await
        .map_err(|error| anyhow::anyhow!("could not initialize Shelly WebSocket: {error}"))
}

fn websocket_url(base_url: &str) -> Result<String> {
    let mut url = reqwest::Url::parse(base_url).context("invalid Shelly URL")?;
    let scheme = match url.scheme() {
        "http" => "ws",
        "https" => "wss",
        _ => bail!("unsupported Shelly URL scheme"),
    };
    url.set_scheme(scheme)
        .map_err(|_| anyhow::anyhow!("invalid Shelly WebSocket scheme"))?;
    url.set_path("/rpc");
    Ok(url.into())
}

fn authentication_challenge(frame: &Value) -> Option<&str> {
    (frame.pointer("/error/code").and_then(Value::as_i64) == Some(401))
        .then(|| frame.pointer("/error/message").and_then(Value::as_str))
        .flatten()
}

fn event_status(params: Option<&Value>) -> Option<Value> {
    let events = params?.get("events")?.as_array()?;
    let mut status = serde_json::Map::new();
    for event in events {
        let component = event.get("component")?.as_str()?;
        let name = event.get("event")?.as_str()?;
        if component.starts_with("input:") {
            status.insert(component.into(), json!({"event": name}));
        }
    }
    (!status.is_empty()).then_some(Value::Object(status))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_local_rpc_websocket_urls() {
        assert_eq!(
            websocket_url("http://10.0.0.42").expect("url"),
            "ws://10.0.0.42/rpc"
        );
        assert_eq!(
            websocket_url("https://relay.local/").expect("url"),
            "wss://relay.local/rpc"
        );
    }

    #[test]
    fn maps_input_events_to_partial_component_status() {
        let params = json!({"events":[{"component":"input:0","event":"single_push"}]});
        assert_eq!(
            event_status(Some(&params)).expect("status")["input:0"]["event"],
            "single_push"
        );
    }
}
