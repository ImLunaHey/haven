use crate::{AppState, domain::RealtimeEvent};
use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;

pub(crate) async fn realtime(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| socket_task(socket, state.tx.subscribe()))
}

async fn socket_task(socket: WebSocket, mut events: broadcast::Receiver<RealtimeEvent>) {
    let (mut output, mut input) = socket.split();
    loop {
        tokio::select! {
            event = events.recv() => {
                let Ok(event) = event else {
                    continue;
                };
                let Ok(payload) = encode_event(&event) else {
                    continue;
                };
                if output.send(Message::Text(payload.into())).await.is_err() {
                    break;
                }
            }
            message = input.next() => {
                if message.is_none() {
                    break;
                }
            }
        }
    }
}

fn encode_event(event: &RealtimeEvent) -> serde_json::Result<String> {
    serde_json::to_string(event)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn realtime_events_include_their_wire_discriminator() {
        let payload = encode_event(&RealtimeEvent::ScenesChanged).expect("serialize event");

        assert_eq!(payload, r#"{"type":"scenes_changed"}"#);
    }
}
