use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;

use crate::{AppState, integrations::nuki::StateSnapshot};

pub(crate) async fn callback(
    State(state): State<AppState>,
    Path((bridge_id, secret)): Path<(String, String)>,
    Json(payload): Json<Value>,
) -> StatusCode {
    let config = state.config.load().nuki.clone();
    let Some(bridge) = config.bridges.iter().find(|bridge| bridge.id == bridge_id) else {
        return StatusCode::NOT_FOUND;
    };
    if bridge.callback_secret.len() < 24
        || !constant_time_eq(secret.as_bytes(), bridge.callback_secret.as_bytes())
    {
        return StatusCode::NOT_FOUND;
    }
    let Some(nuki_id) = payload.get("nukiId").and_then(Value::as_u64) else {
        return StatusCode::UNPROCESSABLE_ENTITY;
    };
    let device_type = payload
        .get("deviceType")
        .or_else(|| payload.get("type"))
        .and_then(Value::as_u64)
        .and_then(|value| u8::try_from(value).ok());
    let Ok(callback_state) = serde_json::from_value::<StateSnapshot>(payload) else {
        return StatusCode::UNPROCESSABLE_ENTITY;
    };
    if crate::nuki_runtime::ingest_callback(
        &state,
        &bridge_id,
        nuki_id,
        device_type,
        callback_state,
    )
    .await
    {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::ACCEPTED
    }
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
    fn callback_secret_comparison_is_exact() {
        assert!(constant_time_eq(
            b"0123456789abcdefghijklmn",
            b"0123456789abcdefghijklmn"
        ));
        assert!(!constant_time_eq(
            b"0123456789abcdefghijklmn",
            b"0123456789abcdefghijklm0"
        ));
    }
}
