use std::time::{Duration, Instant};

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{AppState, integrations::nest};

const STATE_TTL: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct NestAuthorizationResult {
    pub authorization_url: String,
}

#[derive(Debug, Deserialize)]
pub struct NestOAuthCallback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

pub(crate) async fn start(
    State(state): State<AppState>,
) -> Result<Json<NestAuthorizationResult>, (StatusCode, String)> {
    let config = state.config.load().nest.clone();
    if !config.credentials_configured() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Save the Device Access project and OAuth client first".into(),
        ));
    }
    let nonce = rand::rng()
        .sample_iter(rand::distr::Alphanumeric)
        .take(48)
        .map(char::from)
        .collect::<String>();
    let now = Instant::now();
    let mut states = state.nest_oauth_states.lock().await;
    states.retain(|_, created| now.duration_since(*created) < STATE_TTL);
    states.insert(nonce.clone(), now);
    drop(states);
    let url = nest::Client::authorization_url(&config, &nonce)
        .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    Ok(Json(NestAuthorizationResult {
        authorization_url: url.into(),
    }))
}

pub(crate) async fn callback(
    State(state): State<AppState>,
    Query(query): Query<NestOAuthCallback>,
) -> Response {
    match finish_callback(&state, query).await {
        Ok(()) => Html(success_page()).into_response(),
        Err((status, message)) => (status, Html(error_page(&message))).into_response(),
    }
}

async fn finish_callback(
    state: &AppState,
    query: NestOAuthCallback,
) -> Result<(), (StatusCode, String)> {
    if let Some(error) = query.error {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Google declined access: {error}"),
        ));
    }
    let nonce = query
        .state
        .filter(|value| !value.is_empty())
        .ok_or((StatusCode::BAD_REQUEST, "OAuth state is missing".into()))?;
    let created = state.nest_oauth_states.lock().await.remove(&nonce).ok_or((
        StatusCode::BAD_REQUEST,
        "OAuth state is invalid or already used".into(),
    ))?;
    if created.elapsed() >= STATE_TTL {
        return Err((StatusCode::BAD_REQUEST, "OAuth state expired".into()));
    }
    let code = query
        .code
        .filter(|value| !value.is_empty() && value.len() <= 4096)
        .ok_or((
            StatusCode::BAD_REQUEST,
            "Authorization code is missing".into(),
        ))?;
    let config = state.config.load().nest.clone();
    let client = nest::Client::new(config.timeout_seconds)
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    let token = client
        .exchange_code(&config, &code)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    if token.refresh_token.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Google did not return an offline refresh token; reconnect and grant consent".into(),
        ));
    }
    let _guard = state.config_write_lock.lock().await;
    let mut next = (*state.config.load_full()).clone();
    let expires_at = token.expires_at();
    next.nest.access_token = token.access_token;
    next.nest.refresh_token = token.refresh_token;
    next.nest.expires_at = expires_at;
    next.nest.enabled = true;
    let path = crate::integration_settings_api::writable_config_path(state)?;
    let saved = crate::integration_settings_api::save_config(next, path).await?;
    state.config.store(std::sync::Arc::new(saved));
    Ok(())
}

fn success_page() -> &'static str {
    "<!doctype html><meta charset=utf-8><title>Nest connected</title><p>Google Nest is connected to Haven. You can close this window.</p><script>window.opener?.postMessage({type:'haven:nest-connected'},window.location.origin);window.close()</script>"
}

fn error_page(message: &str) -> String {
    format!(
        "<!doctype html><meta charset=utf-8><title>Nest connection failed</title><p>Nest connection failed: {}</p>",
        html_escape(message)
    )
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_provider_errors_before_rendering_html() {
        assert!(error_page("<script>alert('x')</script>").contains("&lt;script&gt;"));
    }
}
