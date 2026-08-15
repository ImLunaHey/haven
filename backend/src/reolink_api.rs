use std::sync::Arc;

use axum::{
    Json,
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::Response,
};
use uuid::Uuid;

use crate::{
    AppState,
    config::GenericCameraTargetConfig,
    integrations::{generic_camera, reolink},
    reolink_models::ReolinkCameraDetails,
};

pub(crate) async fn details(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ReolinkCameraDetails>, StatusCode> {
    let (target, client) = context(&state, &id).await?;
    let recordings = client.recordings(target.channel).await.map_err(|error| {
        tracing::warn!(camera = %id, %error, "Reolink recording search failed");
        match error {
            reolink::ReolinkError::Authentication => StatusCode::UNAUTHORIZED,
            _ => StatusCode::BAD_GATEWAY,
        }
    })?;
    let event_connected = state
        .reolink_event_hosts
        .read()
        .await
        .contains(&target.host_id);
    let events_supported = state
        .reolink_event_supported_hosts
        .read()
        .await
        .contains(&target.host_id);
    Ok(Json(ReolinkCameraDetails {
        camera_id: id,
        events_supported,
        event_connected,
        stream_available: target.stream_url.is_some(),
        recording_search_complete: true,
        recordings: recordings
            .into_iter()
            .map(|recording| recording.info)
            .collect(),
    }))
}

pub(crate) async fn stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let (target, _) = context(&state, &id).await?;
    let rtsp_url = target
        .stream_url
        .clone()
        .ok_or(StatusCode::METHOD_NOT_ALLOWED)?;
    let config = state.config.load();
    let host = config
        .reolink
        .cameras
        .iter()
        .find(|host| host.id == target.host_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let proxy = GenericCameraTargetConfig {
        id: id.clone(),
        name: id.clone(),
        rtsp_url,
        username: host.username.clone(),
        password: host.password.clone(),
        width: 1280,
        height: 720,
        fps: 10,
        ..GenericCameraTargetConfig::default()
    };
    let ffmpeg_path = config.generic_camera.ffmpeg_path.clone();
    drop(config);
    let stream = generic_camera::request_rtsp_stream(&ffmpeg_path, &proxy).map_err(|error| {
        tracing::warn!(camera = %id, %error, "Reolink RTSP stream failed");
        StatusCode::BAD_GATEWAY
    })?;
    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "multipart/x-mixed-replace; boundary=frame",
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn recording(
    State(state): State<AppState>,
    Path((id, recording_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    if Uuid::parse_str(&recording_id).is_err() {
        return Err(StatusCode::NOT_FOUND);
    }
    let (target, client) = context(&state, &id).await?;
    let recording = client
        .recording(target.channel, &recording_id)
        .await
        .map_err(|error| {
            tracing::warn!(camera = %id, %error, "Reolink recording lookup failed");
            StatusCode::BAD_GATEWAY
        })?
        .ok_or(StatusCode::NOT_FOUND)?;
    let range = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());
    let response = client
        .recording_media(target.channel, &recording, range)
        .await
        .map_err(|error| {
            tracing::warn!(camera = %id, %error, "Reolink recording playback failed");
            StatusCode::BAD_GATEWAY
        })?;
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("video/mp4"));
    let status = response.status();
    let content_length = response.headers().get(header::CONTENT_LENGTH).cloned();
    let content_range = response.headers().get(header::CONTENT_RANGE).cloned();
    let accept_ranges = response.headers().get(header::ACCEPT_RANGES).cloned();
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, no-store");
    if let Some(length) = content_length {
        builder = builder.header(header::CONTENT_LENGTH, length);
    }
    if let Some(range) = content_range {
        builder = builder.header(header::CONTENT_RANGE, range);
    }
    if let Some(ranges) = accept_ranges {
        builder = builder.header(header::ACCEPT_RANGES, ranges);
    }
    builder
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn context(
    state: &AppState,
    id: &str,
) -> Result<(reolink::ChannelTarget, Arc<reolink::Client>), StatusCode> {
    if !state.config.load().reolink.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let target = state
        .reolink_targets
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = state
        .reolink_clients
        .read()
        .await
        .get(&target.host_id)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    Ok((target, client))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_route_accepts_only_opaque_uuid_ids() {
        assert!(Uuid::parse_str("../../etc/passwd").is_err());
        assert!(Uuid::parse_str("0795edb8-e2ed-5f14-84c6-5a87bb1d204d").is_ok());
    }
}
