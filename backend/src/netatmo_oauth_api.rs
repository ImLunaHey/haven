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

use crate::{AppState, integrations::netatmo::Client};

const STATE_TTL: Duration = Duration::from_secs(600);

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct NetatmoAuthorizationResult {
    pub authorization_url: String,
}

#[derive(Debug, Deserialize)]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

pub(crate) async fn start(
    State(state): State<AppState>,
) -> Result<Json<NetatmoAuthorizationResult>, (StatusCode, String)> {
    let config = state.config.load().netatmo.clone();
    if !config.credentials_configured() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Save Netatmo OAuth credentials first".into(),
        ));
    }
    let nonce = rand::rng()
        .sample_iter(rand::distr::Alphanumeric)
        .take(48)
        .map(char::from)
        .collect::<String>();
    let now = Instant::now();
    let mut states = state.netatmo_oauth_states.lock().await;
    states.retain(|_, created| now.duration_since(*created) < STATE_TTL);
    states.insert(nonce.clone(), now);
    drop(states);
    let client = Client::new(config.timeout_seconds).map_err(map)?;
    let url = client.authorization_url(&config, &nonce).map_err(map)?;
    Ok(Json(NetatmoAuthorizationResult {
        authorization_url: url.into(),
    }))
}

pub(crate) async fn callback(
    State(state): State<AppState>,
    Query(query): Query<Callback>,
) -> Response {
    match finish(&state, query).await {
        Ok(()) => Html("<!doctype html><meta charset=utf-8><p>Netatmo connected. You can close this window.</p><script>window.opener?.postMessage({type:'haven:netatmo-connected'},window.location.origin);window.close()</script>").into_response(),
        Err((status, message)) => (status, Html(format!("<!doctype html><meta charset=utf-8><p>Connection failed: {}</p>", escape(&message)))).into_response(),
    }
}

async fn finish(state: &AppState, query: Callback) -> Result<(), (StatusCode, String)> {
    if let Some(error) = query.error {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Netatmo declined access: {error}"),
        ));
    }
    let nonce = query
        .state
        .ok_or((StatusCode::BAD_REQUEST, "Missing OAuth state".into()))?;
    let created = state
        .netatmo_oauth_states
        .lock()
        .await
        .remove(&nonce)
        .ok_or((StatusCode::BAD_REQUEST, "Invalid OAuth state".into()))?;
    if created.elapsed() >= STATE_TTL {
        return Err((StatusCode::BAD_REQUEST, "Expired OAuth state".into()));
    }
    let code = query
        .code
        .filter(|code| !code.is_empty() && code.len() <= 4_096)
        .ok_or((StatusCode::BAD_REQUEST, "Missing authorization code".into()))?;
    let config = state.config.load().netatmo.clone();
    let client = Client::new(config.timeout_seconds).map_err(map)?;
    let token = client.exchange(&config, &code).await.map_err(map)?;
    if token.refresh_token.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Netatmo did not return a refresh token".into(),
        ));
    }
    let _guard = state.config_write_lock.lock().await;
    let mut next = (*state.config.load_full()).clone();
    let expires_at = token.expires_at();
    next.netatmo.access_token = token.access_token;
    next.netatmo.refresh_token = token.refresh_token;
    next.netatmo.expires_at = expires_at;
    next.netatmo.enabled = true;
    let path = crate::integration_settings_api::writable_config_path(state)?;
    let saved = crate::integration_settings_api::save_config(next, path).await?;
    state.config.store(std::sync::Arc::new(saved));
    Ok(())
}

fn map(error: crate::integrations::netatmo::Error) -> (StatusCode, String) {
    (StatusCode::BAD_GATEWAY, error.to_string())
}
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
