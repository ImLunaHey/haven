use super::{ApiError, coordinator, execute, player, refresh};
use crate::{
    AppState, DlnaBrowseResult, SonosFavoritePlaybackInput, SonosGroupCommandInput,
    SonosGroupingInput, SonosQueueAddInput,
    integrations::{sonos, upnp},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct QueueQuery {
    #[serde(default)]
    start: u32,
    #[serde(default = "default_count")]
    count: u32,
}

fn default_count() -> u32 {
    100
}

pub(crate) async fn queue(
    State(state): State<AppState>,
    Path(group_id): Path<String>,
    Query(query): Query<QueueQuery>,
) -> Result<Json<DlnaBrowseResult>, ApiError> {
    if query.count == 0 || query.count > 200 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid queue range".into(),
        ));
    }
    let device = coordinator(&state, &group_id).await?;
    let mut result = upnp::browse_media_server(
        &super::client(&state)?,
        &device,
        "Q:0",
        query.start,
        query.count,
        None,
        crate::DlnaSortOrder::Default,
    )
    .await
    .map_err(protocol_error)?;
    result.server_id = group_id;
    Ok(Json(result))
}

pub(crate) async fn group_command(
    State(state): State<AppState>,
    Path(group_id): Path<String>,
    Json(input): Json<SonosGroupCommandInput>,
) -> Result<StatusCode, ApiError> {
    let device = coordinator(&state, &group_id).await?;
    let (command, play_after) = match input {
        SonosGroupCommandInput::Play => (sonos::SonosCommand::Play, false),
        SonosGroupCommandInput::Pause => (sonos::SonosCommand::Pause, false),
        SonosGroupCommandInput::Stop => (sonos::SonosCommand::Stop, false),
        SonosGroupCommandInput::Next => (sonos::SonosCommand::Next, false),
        SonosGroupCommandInput::Previous => (sonos::SonosCommand::Previous, false),
        SonosGroupCommandInput::ClearQueue => (sonos::SonosCommand::ClearQueue, false),
        SonosGroupCommandInput::PlayQueue { index } => {
            (sonos::SonosCommand::SeekTrack { index }, true)
        }
        SonosGroupCommandInput::RemoveQueueItem { index } => {
            (sonos::SonosCommand::RemoveQueueItem { index }, false)
        }
        SonosGroupCommandInput::SetPlayMode { mode } => (
            sonos::SonosCommand::SetPlayMode {
                mode: sonos::SonosPlayMode::parse(&mode).ok_or((
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Invalid Sonos play mode".into(),
                ))?,
            },
            false,
        ),
        SonosGroupCommandInput::SetCrossfade { enabled } => {
            (sonos::SonosCommand::SetCrossfade { enabled }, false)
        }
    };
    execute(&state, &device, &command).await?;
    if play_after {
        execute(&state, &device, &sonos::SonosCommand::Play).await?;
    }
    refresh(&state).await;
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn group_player(
    State(state): State<AppState>,
    Path(player_id): Path<String>,
    Json(input): Json<SonosGroupingInput>,
) -> Result<StatusCode, ApiError> {
    let device = player(&state, &player_id).await?;
    let command = match input {
        SonosGroupingInput::Join { coordinator_id } => {
            let coordinator = player(&state, &coordinator_id).await?;
            sonos::SonosCommand::Join {
                coordinator_uid: coordinator.udn,
            }
        }
        SonosGroupingInput::Unjoin => sonos::SonosCommand::Unjoin,
    };
    execute(&state, &device, &command).await?;
    refresh(&state).await;
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn add_queue_item(
    State(state): State<AppState>,
    Path(group_id): Path<String>,
    Json(input): Json<SonosQueueAddInput>,
) -> Result<StatusCode, ApiError> {
    let device = coordinator(&state, &group_id).await?;
    let command = sonos::queue_url(
        &input.uri,
        &input.title,
        input.position.unwrap_or(0),
        input.as_next,
    )
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    execute(&state, &device, &command).await?;
    refresh(&state).await;
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn play_favorite(
    State(state): State<AppState>,
    Path(favorite_id): Path<String>,
    Json(input): Json<SonosFavoritePlaybackInput>,
) -> Result<StatusCode, ApiError> {
    let favorite = state
        .sonos
        .favorites()
        .await
        .into_iter()
        .find(|favorite| favorite.id == favorite_id)
        .ok_or((StatusCode::NOT_FOUND, "Sonos favourite not found".into()))?;
    let device = coordinator(&state, &input.group_id).await?;
    if uses_queue(&favorite.uri) {
        let uid = sonos::address(&device.udn)
            .and_then(|address| address.strip_prefix("sonos:").map(str::to_owned))
            .ok_or((
                StatusCode::BAD_GATEWAY,
                "Sonos coordinator identity is invalid".into(),
            ))?;
        for command in [
            sonos::SonosCommand::ClearQueue,
            sonos::SonosCommand::AddUriToQueue {
                uri: favorite.uri,
                metadata: favorite.metadata,
                position: 0,
                as_next: false,
            },
            sonos::SonosCommand::SetUri {
                uri: format!("x-rincon-queue:{uid}#0"),
                metadata: String::new(),
            },
            sonos::SonosCommand::SeekTrack { index: 0 },
            sonos::SonosCommand::Play,
        ] {
            execute(&state, &device, &command).await?;
        }
    } else {
        execute(
            &state,
            &device,
            &sonos::SonosCommand::SetUri {
                uri: favorite.uri,
                metadata: favorite.metadata,
            },
        )
        .await?;
        execute(&state, &device, &sonos::SonosCommand::Play).await?;
    }
    refresh(&state).await;
    Ok(StatusCode::ACCEPTED)
}

fn uses_queue(uri: &str) -> bool {
    uri.starts_with("x-rincon-cpcontainer:") || uri.starts_with("x-rincon-playlist:")
}

fn protocol_error(error: anyhow::Error) -> ApiError {
    tracing::warn!(%error, "Sonos queue request failed");
    (
        StatusCode::BAD_GATEWAY,
        "The Sonos player rejected the queue request".into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_favourites_use_the_coordinator_queue() {
        assert!(uses_queue("x-rincon-cpcontainer:album"));
        assert!(uses_queue("x-rincon-playlist:RINCON#1"));
        assert!(!uses_queue("x-sonosapi-stream:station"));
        assert_eq!(default_count(), 100);
    }
}
