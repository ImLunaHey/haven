use crate::{
    AppState, Device, DlnaBrowseResult, DlnaPlaybackInput, DlnaPlaybackResult, DlnaServer,
    DlnaSortOrder, integration_ingest::ingest_observations_with_metadata, integrations::upnp,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

pub(crate) async fn dlna_servers(State(state): State<AppState>) -> Json<Vec<DlnaServer>> {
    let devices = state.upnp.devices().await;
    let client = upnp::client(&state.config.load().upnp).ok();
    let mut servers = Vec::new();
    for device in &devices {
        if let Some(mut server) = upnp::media_server(device) {
            if let Some(client) = &client {
                upnp::media_server_capabilities(client, device, &mut server).await;
            }
            servers.push(server);
        }
    }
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
    search: Option<String>,
    #[serde(default)]
    sort: DlnaSortOrder,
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
    if query.count == 0
        || query.count > 200
        || query.object_id.len() > 512
        || query.search.as_deref().is_some_and(|search| {
            !(2..=120).contains(&search.trim().len()) || search.chars().any(char::is_control)
        })
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid browse range or object id".into(),
        ));
    }
    let device = state
        .upnp
        .device(&id)
        .await
        .ok_or((StatusCode::NOT_FOUND, "DLNA server not found".into()))?;
    let config = state.config.load().upnp.clone();
    if !config.enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "UPnP discovery is disabled".into(),
        ));
    }
    let client = upnp::client(&config).map_err(internal_error)?;
    upnp::browse_media_server(
        &client,
        &device,
        &query.object_id,
        query.start,
        query.count,
        query.search.as_deref(),
        query.sort,
    )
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

pub(crate) async fn dlna_play(
    State(state): State<AppState>,
    Json(input): Json<DlnaPlaybackInput>,
) -> Result<Json<DlnaPlaybackResult>, (StatusCode, String)> {
    if input.server_id.is_empty()
        || input.server_id.len() > 512
        || input.object_id.is_empty()
        || input.object_id.len() > 512
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid server or media object id".into(),
        ));
    }
    let config = state.config.load().upnp.clone();
    if !config.enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "UPnP discovery is disabled".into(),
        ));
    }
    let server = state
        .upnp
        .device(&input.server_id)
        .await
        .ok_or((StatusCode::NOT_FOUND, "DLNA server not found".into()))?;
    let (renderer_address, renderer) = renderer(&state, input.renderer_id).await?;
    let client = upnp::client(&config).map_err(internal_error)?;
    let object = upnp::resolve_media_object(&client, &server, &input.object_id)
        .await
        .map_err(|error| playback_error(error, &server.name, &renderer.name))?;
    let previous = state.upnp.take_connection(&renderer_address).await;
    let (selection, connection) = upnp::play_media_object(&client, &renderer, object, previous)
        .await
        .map_err(|error| playback_error(error, &server.name, &renderer.name))?;
    if let Some(connection) = connection {
        state
            .upnp
            .set_connection(renderer_address.clone(), connection)
            .await;
    }
    reconcile_renderer(&state, &client, &renderer_address, &renderer).await;
    Ok(Json(DlnaPlaybackResult {
        renderer_id: input.renderer_id,
        title: selection.title,
        resource_url: selection.resource.url,
        mime_type: selection.resource.mime_type,
        protocol_info: selection.protocol_info,
    }))
}

async fn renderer(
    state: &AppState,
    renderer_id: uuid::Uuid,
) -> Result<(String, upnp::UpnpDevice), (StatusCode, String)> {
    let address = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == renderer_id)
            .and_then(upnp_renderer_address)
            .ok_or((StatusCode::NOT_FOUND, "DLNA renderer not found".into()))?
    };
    let renderer = state
        .upnp
        .device(&address)
        .await
        .ok_or((StatusCode::NOT_FOUND, "DLNA renderer is offline".into()))?;
    Ok((address, renderer))
}

async fn reconcile_renderer(
    state: &AppState,
    client: &reqwest::Client,
    address: &str,
    renderer: &upnp::UpnpDevice,
) {
    let observations = upnp::observe(client, renderer).await;
    ingest_observations_with_metadata(
        state,
        address,
        &renderer.name,
        "upnp",
        None,
        renderer.manufacturer.clone(),
        renderer.model.clone(),
        observations,
    )
    .await;
}

fn playback_error(error: anyhow::Error, server: &str, renderer: &str) -> (StatusCode, String) {
    tracing::warn!(%error, server, renderer, "DLNA playback failed");
    (
        StatusCode::BAD_GATEWAY,
        "The renderer could not play a compatible version of this item".into(),
    )
}

fn upnp_renderer_address(device: &Device) -> Option<String> {
    let uses_upnp = device.metadata.protocol.as_deref() == Some("upnp")
        || device.metadata.integration.as_deref() == Some("upnp");
    (uses_upnp
        && device
            .capabilities
            .iter()
            .any(|capability| capability.kind == crate::CapabilityKind::MediaState))
    .then(|| device.metadata.address.clone())
    .flatten()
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
    use crate::seed;
    #[test]
    fn browse_defaults_are_bounded() {
        assert_eq!(root_object(), "0");
        assert_eq!(default_count(), 100);
    }

    #[test]
    fn sort_defaults_to_server_order() {
        assert_eq!(DlnaSortOrder::default(), DlnaSortOrder::Default);
    }

    #[test]
    fn accepts_only_claimed_upnp_media_renderers() {
        let mut device = seed::seed().0.rooms.remove(0).devices.remove(0);
        device.metadata.protocol = Some("upnp".into());
        device.metadata.address = Some("upnp:renderer".into());
        assert!(upnp_renderer_address(&device).is_none());
        device.capabilities.push(crate::Capability {
            id: uuid::Uuid::new_v4(),
            kind: crate::CapabilityKind::MediaState,
            name: "Playback".into(),
            writable: true,
            unit: None,
            value: crate::CapabilityValue::Text("stop".into()),
            state_class: None,
            options: vec!["play".into(), "pause".into(), "stop".into()],
            constraints: None,
        });
        assert_eq!(
            upnp_renderer_address(&device).as_deref(),
            Some("upnp:renderer")
        );
        device.metadata.protocol = Some("mqtt".into());
        assert!(upnp_renderer_address(&device).is_none());
    }
}
