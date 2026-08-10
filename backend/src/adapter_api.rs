use crate::{
    AppState,
    integration_ingest::{ingest_observations, ingest_observations_with_metadata},
    integrations,
};
use axum::{
    Json,
    body::to_bytes,
    extract::{
        Path, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;

pub(crate) async fn adapter_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(event): Json<integrations::AdapterEvent>,
) -> Result<StatusCode, StatusCode> {
    let config = s.config.load();
    if !config.adapters.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let supplied = headers
        .get("x-haven-adapter-token")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !config.adapters.tokens.iter().any(|token| token == supplied) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !event.validate() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = format!("{}:{}", event.adapter.trim(), event.address.trim());
    let name = event.name.trim().to_string();
    let protocol = event.protocol.trim().to_string();
    let rssi = event.rssi;
    let observations = event.into_observations();
    drop(config);
    ingest_observations(&s, &address, &name, &protocol, rssi, observations).await;
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn recipe_webhook(
    State(s): State<AppState>,
    Path(id): Path<String>,
    request: Request,
) -> Result<StatusCode, StatusCode> {
    let config = s.config.load_full();
    if !config.services.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let target = config
        .services
        .recipe_targets
        .iter()
        .find(|target| target.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let supplied = request
        .headers()
        .get("x-haven-webhook-secret")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !constant_time_secret_eq(supplied, &target.webhook_secret) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let bytes = to_bytes(
        request.into_body(),
        integrations::recipe_monitor::MAX_RESPONSE_BYTES,
    )
    .await
    .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let payload: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
    let sample = integrations::recipe_monitor::webhook(&target, &payload)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    ingest_observations_with_metadata(
        &s,
        &format!("service:{}:{}", sample.protocol, target.id),
        &target.name,
        &sample.protocol,
        None,
        Some(sample.manufacturer),
        Some(sample.model),
        sample.observations,
    )
    .await;
    Ok(StatusCode::ACCEPTED)
}

fn constant_time_secret_eq(supplied: &str, expected: &str) -> bool {
    use sha2::{Digest, Sha256};
    let supplied = Sha256::digest(supplied.as_bytes());
    let expected = Sha256::digest(expected.as_bytes());
    supplied
        .iter()
        .zip(expected.iter())
        .fold(0_u8, |difference, (left, right)| {
            difference | (left ^ right)
        })
        == 0
}

pub(crate) async fn adapter_commands(
    State(s): State<AppState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, StatusCode> {
    let supplied = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let config = s.config.load();
    if !config.adapters.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    if !config.adapters.tokens.iter().any(|token| token == supplied) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let receiver = s.adapter_tx.subscribe();
    Ok(ws.on_upgrade(move |socket| adapter_command_socket(socket, receiver)))
}

async fn adapter_command_socket(
    socket: WebSocket,
    mut receiver: broadcast::Receiver<integrations::AdapterCommand>,
) {
    let (mut output, mut input) = socket.split();
    loop {
        tokio::select! {
            command = receiver.recv() => match command {
                Ok(command) => {
                    let Ok(text) = serde_json::to_string(&command) else { continue };
                    if output.send(Message::Text(text.into())).await.is_err() { break; }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            },
            message = input.next() => if message.is_none() { break },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhook_secret_comparison_uses_full_digest() {
        assert!(constant_time_secret_eq(
            "sixteen-byte-secret",
            "sixteen-byte-secret"
        ));
        assert!(!constant_time_secret_eq(
            "sixteen-byte-secret",
            "sixteen-byte-secreu"
        ));
        assert!(!constant_time_secret_eq("short", "sixteen-byte-secret"));
    }
}
