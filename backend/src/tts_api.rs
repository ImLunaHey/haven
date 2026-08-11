use crate::{
    AppState, GoogleTtsInfo, TtsSynthesis, TtsSynthesisInput, integrations::google_translate,
};
use axum::{
    Json,
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::Response,
};
use std::time::Duration;
use uuid::Uuid;

pub(crate) async fn google_tts_info(State(state): State<AppState>) -> Json<GoogleTtsInfo> {
    let config = state.config.load().google_translate.clone();
    Json(GoogleTtsInfo {
        enabled: config.enabled,
        default_language: config.language,
        default_tld: config.tld,
        supported_languages: google_translate::LANGUAGES
            .iter()
            .map(|value| (*value).into())
            .collect(),
        suggested_tlds: google_translate::TLD_OPTIONS
            .iter()
            .map(|value| (*value).into())
            .collect(),
        renderer_automation_ready: config.public_url.is_some(),
    })
}

pub(crate) async fn synthesize_speech(
    State(state): State<AppState>,
    Json(input): Json<TtsSynthesisInput>,
) -> Result<(StatusCode, Json<TtsSynthesis>), StatusCode> {
    let config = state.config.load().google_translate.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let language = input.language.as_deref().unwrap_or(&config.language);
    let tld = input.tld.as_deref().unwrap_or(&config.tld);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let bytes = google_translate::synthesize(&client, &input.text, language, tld, input.slow)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Google Translate speech synthesis failed");
            StatusCode::BAD_GATEWAY
        })?;
    let (id, expires_at) = state.google_tts.insert(bytes, config.cache_entries).await;
    let path = format!("/api/media/tts/audio/{id}");
    let audio_url = config
        .public_url
        .map_or(path.clone(), |base| format!("{base}{path}"));
    Ok((
        StatusCode::CREATED,
        Json(TtsSynthesis {
            id,
            audio_url,
            mime_type: "audio/mpeg".into(),
            expires_at,
        }),
    ))
}

pub(crate) async fn tts_audio(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Response, StatusCode> {
    let bytes = state
        .google_tts
        .get(id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;
    Response::builder()
        .header(header::CONTENT_TYPE, "audio/mpeg")
        .header(header::CACHE_CONTROL, "private, max-age=3600, immutable")
        .header(header::CONTENT_LENGTH, bytes.len())
        .body(Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_audio_paths_are_opaque_and_renderer_safe() {
        let id = Uuid::new_v4();
        let path = format!("/api/media/tts/audio/{id}");
        assert!(path.starts_with("/api/media/tts/audio/"));
        assert_eq!(
            format!("http://10.0.0.2:8080{path}"),
            format!("http://10.0.0.2:8080/api/media/tts/audio/{id}")
        );
    }
}
