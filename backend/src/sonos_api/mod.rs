mod alarms;
mod artwork;
mod overview;
mod playback;

pub(crate) use alarms::{create_alarm, delete_alarm, set_alarm_enabled, update_alarm};
pub(crate) use artwork::favorite_artwork;
pub(crate) use overview::{favorites, overview};
pub(crate) use playback::{add_queue_item, group_command, group_player, play_favorite, queue};

use crate::{
    AppState,
    integrations::{sonos, upnp},
};
use axum::http::StatusCode;

type ApiError = (StatusCode, String);

fn client(state: &AppState) -> Result<reqwest::Client, ApiError> {
    let config = state.config.load().sonos.clone();
    if !config.enabled {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "Sonos is disabled".into()));
    }
    upnp::client(&crate::config::UpnpConfig {
        enabled: true,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
    })
    .map_err(|error| {
        tracing::warn!(%error, "could not create Sonos client");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create the local Sonos client".into(),
        )
    })
}

async fn coordinator(state: &AppState, group_id: &str) -> Result<upnp::UpnpDevice, ApiError> {
    let topology = state.sonos.topology().await.ok_or((
        StatusCode::SERVICE_UNAVAILABLE,
        "Sonos topology is unavailable".into(),
    ))?;
    let group = topology
        .groups
        .iter()
        .find(|group| group.id == group_id)
        .ok_or((StatusCode::NOT_FOUND, "Sonos group not found".into()))?;
    player(state, &format!("sonos:{}", group.coordinator)).await
}

async fn player(state: &AppState, player_id: &str) -> Result<upnp::UpnpDevice, ApiError> {
    if !player_id.starts_with("sonos:") || player_id.len() > 160 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Sonos player id".into(),
        ));
    }
    state
        .sonos
        .device(player_id)
        .await
        .ok_or((StatusCode::NOT_FOUND, "Sonos player not found".into()))
}

async fn execute(
    state: &AppState,
    device: &upnp::UpnpDevice,
    command: &sonos::SonosCommand,
) -> Result<(), ApiError> {
    sonos::execute(&client(state)?, device, command)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = %device.name, "Sonos API command failed");
            (
                StatusCode::BAD_GATEWAY,
                "The Sonos player rejected the command".into(),
            )
        })
}

async fn refresh(state: &AppState) {
    crate::sonos_runtime::refresh_now(state).await;
}
