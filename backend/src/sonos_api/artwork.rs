use super::ApiError;
use crate::AppState;
use axum::{
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::Response,
};
use futures::StreamExt;

const MAX_ARTWORK_BYTES: usize = 5 * 1024 * 1024;

pub(crate) async fn favorite_artwork(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let url = state
        .sonos
        .favorites()
        .await
        .into_iter()
        .find(|favorite| favorite.id == id)
        .and_then(|favorite| favorite.artwork_url)
        .ok_or((
            StatusCode::NOT_FOUND,
            "Sonos favourite artwork not found".into(),
        ))?;
    let response = super::client(&state)?.get(url).send().await.map_err(|_| {
        (
            StatusCode::BAD_GATEWAY,
            "Could not load Sonos artwork".into(),
        )
    })?;
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|length| length > MAX_ARTWORK_BYTES as u64)
    {
        return Err((
            StatusCode::BAD_GATEWAY,
            "Sonos artwork was unavailable".into(),
        ));
    }
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .filter(|value| value.starts_with("image/"))
        .unwrap_or("image/jpeg")
        .to_owned();
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                "Could not read Sonos artwork".into(),
            )
        })?;
        if body.len() + chunk.len() > MAX_ARTWORK_BYTES {
            return Err((
                StatusCode::BAD_GATEWAY,
                "Sonos artwork was too large".into(),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, max-age=300")
        .body(Body::from(body))
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not return Sonos artwork".into(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artwork_proxy_has_a_deliberate_small_bound() {
        assert_eq!(MAX_ARTWORK_BYTES, 5_242_880);
    }
}
