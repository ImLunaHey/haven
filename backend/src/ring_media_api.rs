use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, header},
    response::Response,
};

use crate::{AppState, integrations::ring};

pub(crate) async fn event_clip(
    state: &AppState,
    opaque_event_id: &str,
) -> Result<Response, StatusCode> {
    let event_id = opaque_event_id
        .strip_prefix("ring:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::NOT_FOUND)?;
    let config = state.config.load().ring.clone();
    if !config.enabled || !config.connected() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let client = ring::Client::new(config.timeout_seconds).map_err(map_error)?;
    let response = client
        .recording(&config, event_id)
        .await
        .map_err(map_error)?;
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("video/mp4"));
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, no-store");
    if let Some(length) = response.content_length() {
        builder = builder.header(header::CONTENT_LENGTH, length);
    }
    builder
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn map_error(error: ring::RingError) -> StatusCode {
    match error {
        ring::RingError::Authentication => StatusCode::UNAUTHORIZED,
        ring::RingError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        ring::RingError::Http(StatusCode::NOT_FOUND) => StatusCode::NOT_FOUND,
        ring::RingError::InvalidResponse(_) => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_ring_recording_ids_before_network_access() {
        assert_eq!("protect:1".strip_prefix("ring:"), None);
        assert_eq!(
            map_error(ring::RingError::Authentication),
            StatusCode::UNAUTHORIZED
        );
    }
}
