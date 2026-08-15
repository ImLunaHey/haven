use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use serde_json::{Value, json};

use crate::{AppState, integrations::netatmo};

pub(crate) async fn webhook(
    State(state): State<AppState>,
    Path(secret): Path<String>,
    Json(payload): Json<Value>,
) -> StatusCode {
    let expected = state.config.load().netatmo.webhook_secret.clone();
    if expected.len() < 24 || !constant_time_eq(secret.as_bytes(), expected.as_bytes()) {
        return StatusCode::NOT_FOUND;
    }
    if let Some(event) = event(&state, payload).await {
        crate::camera_event_runtime::record_camera_event(&state, event).await;
    }
    StatusCode::NO_CONTENT
}

async fn event(state: &AppState, payload: Value) -> Option<crate::CameraEvent> {
    let mut value = payload.as_object()?.clone();
    let event_type = value
        .get("event_type")
        .or_else(|| value.get("type"))
        .or_else(|| value.get("sub_type"))
        .and_then(Value::as_str)?
        .to_owned();
    let camera_id = value
        .get("camera_id")
        .or_else(|| value.get("device_id"))
        .and_then(Value::as_str)?
        .to_owned();
    value
        .entry("time")
        .or_insert_with(|| json!(Utc::now().timestamp()));
    let generated_id = stable_id(&Value::Object(value.clone()));
    value
        .entry("id")
        .or_insert_with(|| Value::String(generated_id));
    value.entry("camera_id").or_insert(Value::String(camera_id));
    value
        .entry("event_type")
        .or_insert(Value::String(event_type));
    let devices = state
        .netatmo_devices
        .read()
        .await
        .values()
        .cloned()
        .collect::<Vec<_>>();
    netatmo::camera_event(&Value::Object(value), &devices)
}

fn stable_id(value: &Value) -> String {
    value
        .to_string()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            hash.wrapping_mul(0x100_0000_01b3) ^ byte as u64
        })
        .to_string()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (left, right)| {
            difference | (left ^ right)
        })
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhook_secret_comparison_is_exact() {
        assert!(constant_time_eq(
            b"abcdefghijklmnopqrstuvwxyz",
            b"abcdefghijklmnopqrstuvwxyz"
        ));
        assert!(!constant_time_eq(
            b"abcdefghijklmnopqrstuvwxy0",
            b"abcdefghijklmnopqrstuvwxyz"
        ));
        assert!(!constant_time_eq(b"short", b"longer"));
    }
}
