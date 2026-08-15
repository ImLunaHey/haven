use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, header},
    response::Response,
};

use crate::{AppState, integrations::nest};

pub(crate) async fn event_image(
    state: &AppState,
    opaque_event_id: &str,
    camera_id: Option<&str>,
) -> Result<Response, StatusCode> {
    let event_id = opaque_event_id
        .strip_prefix("nest:")
        .filter(|value| valid_id(value))
        .ok_or(StatusCode::NOT_FOUND)?;
    let device_id = camera_id
        .and_then(|value| value.strip_prefix("nest:"))
        .filter(|value| valid_id(value))
        .ok_or(StatusCode::NOT_FOUND)?;
    let mut config = state.config.load().nest.clone();
    if !config.enabled || !config.connected() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .nest_devices
        .read()
        .await
        .get(device_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = nest::Client::new(config.timeout_seconds).map_err(map_error)?;
    if config.expires_at <= chrono::Utc::now().timestamp() + 120 {
        config = crate::nest_runtime::refresh_token(state, &client)
            .await
            .map_err(map_error)?;
    }
    let response = client
        .event_image(&config, &device.name, event_id)
        .await
        .map_err(map_error)?;
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn map_error(error: nest::NestError) -> StatusCode {
    match error {
        nest::NestError::Authentication => StatusCode::UNAUTHORIZED,
        nest::NestError::Forbidden => StatusCode::FORBIDDEN,
        nest::NestError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        nest::NestError::Http(StatusCode::NOT_FOUND) => StatusCode::NOT_FOUND,
        nest::NestError::InvalidResponse(_) => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_and_device_ids_are_bounded_before_network_access() {
        assert!(valid_id("event_1-abc.def"));
        assert!(!valid_id("../event"));
        assert!(!valid_id("event?token=secret"));
    }
}
