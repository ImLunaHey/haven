use crate::{AppState, DlnaBrowseResult, DlnaServer, integrations::upnp};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

pub(crate) async fn dlna_servers(State(state): State<AppState>) -> Json<Vec<DlnaServer>> {
    let mut servers = state
        .upnp_devices
        .read()
        .await
        .values()
        .filter_map(upnp::media_server)
        .collect::<Vec<_>>();
    servers.sort_by_key(|server| server.name.to_lowercase());
    Json(servers)
}

#[derive(Debug, Deserialize)]
pub(crate) struct DlnaBrowseQuery {
    #[serde(default = "root_object")]
    object_id: String,
    #[serde(default)]
    start: u32,
    #[serde(default = "default_count")]
    count: u32,
}

fn root_object() -> String {
    "0".into()
}
fn default_count() -> u32 {
    100
}

pub(crate) async fn dlna_browse(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<DlnaBrowseQuery>,
) -> Result<Json<DlnaBrowseResult>, (StatusCode, String)> {
    if query.count == 0 || query.count > 200 || query.object_id.len() > 512 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid browse range or object id".into(),
        ));
    }
    let device = state
        .upnp_devices
        .read()
        .await
        .get(&id)
        .cloned()
        .ok_or((StatusCode::NOT_FOUND, "DLNA server not found".into()))?;
    let config = state.config.load().upnp.clone();
    if !config.enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "UPnP discovery is disabled".into(),
        ));
    }
    let client = upnp::client(&config).map_err(internal_error)?;
    upnp::browse_media_server(&client, &device, &query.object_id, query.start, query.count)
        .await
        .map(Json)
        .map_err(|error| {
            tracing::warn!(%error, server = %device.name, "DLNA browse failed");
            (
                StatusCode::BAD_GATEWAY,
                "The media server rejected the browse request".into(),
            )
        })
}

fn internal_error(error: anyhow::Error) -> (StatusCode, String) {
    tracing::warn!(%error, "could not create DLNA client");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Could not create the local media client".into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browse_defaults_are_bounded() {
        assert_eq!(root_object(), "0");
        assert_eq!(default_count(), 100);
    }
}
