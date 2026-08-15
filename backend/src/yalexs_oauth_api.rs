use crate::{
    AppState,
    integrations::yalexs::{Brand, Client},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use ts_rs::TS;
const TTL: Duration = Duration::from_secs(600);
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct YaleXsAuthorizationResult {
    pub authorization_url: String,
}
#[derive(Debug, Deserialize)]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}
fn brand(value: &str) -> Option<Brand> {
    match value {
        "august" => Some(Brand::August),
        "yale" => Some(Brand::Yale),
        _ => None,
    }
}
pub(crate) async fn start(
    State(state): State<AppState>,
    Path(value): Path<String>,
) -> Result<Json<YaleXsAuthorizationResult>, (StatusCode, String)> {
    let brand = brand(&value).ok_or((StatusCode::NOT_FOUND, "Unknown account brand".into()))?;
    let config = match brand {
        Brand::August => state.config.load().august.clone(),
        Brand::Yale => state.config.load().yale.clone(),
    };
    if !config.credentials_configured() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Save OAuth credentials first".into(),
        ));
    }
    let nonce = rand::rng()
        .sample_iter(rand::distr::Alphanumeric)
        .take(48)
        .map(char::from)
        .collect::<String>();
    let now = Instant::now();
    let mut states = state.yalexs_oauth_states.lock().await;
    states.retain(|_, (created, _)| now.duration_since(*created) < TTL);
    states.insert(nonce.clone(), (now, brand.id().into()));
    drop(states);
    let client = Client::new(brand, config.timeout_seconds).map_err(map)?;
    let url = client.authorization_url(&config, &nonce).map_err(map)?;
    Ok(Json(YaleXsAuthorizationResult {
        authorization_url: url.into(),
    }))
}
pub(crate) async fn callback(
    State(state): State<AppState>,
    Path(value): Path<String>,
    Query(query): Query<Callback>,
) -> Response {
    match finish(&state, &value, query).await {
        Ok(()) => Html(format!(
            "<!doctype html><meta charset=utf-8><p>Account connected. You can close this window.</p><script>window.opener?.postMessage({{type:'haven:yalexs-connected',brand:'{}'}},window.location.origin);window.close()</script>",
            escape(&value)
        ))
        .into_response(),
        Err((status, message)) => (
            status,
            Html(format!(
                "<!doctype html><meta charset=utf-8><p>Connection failed: {}</p>",
                escape(&message)
            )),
        )
            .into_response(),
    }
}
async fn finish(
    state: &AppState,
    value: &str,
    query: Callback,
) -> Result<(), (StatusCode, String)> {
    let brand = brand(value).ok_or((StatusCode::NOT_FOUND, "Unknown account brand".into()))?;
    if let Some(error) = query.error {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Provider declined access: {error}"),
        ));
    }
    let nonce = query
        .state
        .ok_or((StatusCode::BAD_REQUEST, "Missing OAuth state".into()))?;
    let (created, expected) = state
        .yalexs_oauth_states
        .lock()
        .await
        .remove(&nonce)
        .ok_or((StatusCode::BAD_REQUEST, "Invalid OAuth state".into()))?;
    if created.elapsed() >= TTL || expected != brand.id() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Expired or mismatched OAuth state".into(),
        ));
    }
    let code = query
        .code
        .filter(|v| !v.is_empty() && v.len() <= 4096)
        .ok_or((StatusCode::BAD_REQUEST, "Missing authorization code".into()))?;
    let config = match brand {
        Brand::August => state.config.load().august.clone(),
        Brand::Yale => state.config.load().yale.clone(),
    };
    let client = Client::new(brand, config.timeout_seconds).map_err(map)?;
    let token = client.exchange(&config, &code).await.map_err(map)?;
    if token.refresh_token.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Provider did not return a refresh token".into(),
        ));
    }
    let expires = token.expires_at();
    let _guard = state.config_write_lock.lock().await;
    let mut next = (*state.config.load_full()).clone();
    let target = match brand {
        Brand::August => &mut next.august,
        Brand::Yale => &mut next.yale,
    };
    target.access_token = token.access_token;
    target.refresh_token = token.refresh_token;
    target.expires_at = expires;
    target.enabled = true;
    let path = crate::integration_settings_api::writable_config_path(state)?;
    let saved = crate::integration_settings_api::save_config(next, path).await?;
    state.config.store(std::sync::Arc::new(saved));
    Ok(())
}
fn map(error: crate::integrations::yalexs::Error) -> (StatusCode, String) {
    (StatusCode::BAD_GATEWAY, error.to_string())
}
fn escape(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
