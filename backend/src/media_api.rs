use crate::{activity_runtime::record_activity, jellyfin_runtime::fetch_overview, *};
use serde::Deserialize;

pub(crate) async fn media(State(s): State<AppState>) -> Json<MediaOverview> {
    Json(s.media.read().await.clone())
}

pub(crate) async fn media_library(State(s): State<AppState>) -> Json<Vec<MediaItem>> {
    Json(s.media_library.read().await.clone())
}

pub(crate) async fn media_automation_readiness(
    State(s): State<AppState>,
) -> Json<MediaAutomationReadiness> {
    let config = s.config.load();
    let location_configured =
        config.household.latitude.is_some() && config.household.longitude.is_some();
    drop(config);
    Json(MediaAutomationReadiness {
        location_configured,
        scenes_available: !s.scenes.read().await.is_empty(),
        players_available: !s.media.read().await.sessions.is_empty(),
        cameras_available: !s.cameras.read().await.is_empty(),
    })
}

pub(crate) async fn create_media_automation_preset(
    State(s): State<AppState>,
    Json(preset): Json<MediaAutomationPresetInput>,
) -> Result<(StatusCode, Json<Vec<Automation>>), StatusCode> {
    let config = s.config.load();
    if config.household.latitude.is_none() || config.household.longitude.is_none() {
        return Err(StatusCode::CONFLICT);
    }
    drop(config);
    let player = preset
        .device_name
        .as_ref()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    let sessions = s.media.read().await.sessions.clone();
    if let Some(name) = player.as_ref()
        && !sessions.iter().any(|session| session.device_name == *name)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if let Some(camera_id) = preset.camera_id.as_ref()
        && !s
            .cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == *camera_id)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let player_can_control = sessions.iter().any(|session| {
        session.supports_remote_control
            && player
                .as_ref()
                .is_none_or(|name| session.device_name.eq_ignore_ascii_case(name))
    });
    let inputs = media_automation_preset_inputs(&preset, player, player_can_control);
    for input in &inputs {
        validate_automation(&s, input).await?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(|input| Automation {
            id: Uuid::new_v4(),
            name: input.name,
            enabled: input.enabled,
            trigger: input.trigger,
            conditions: input.conditions,
            actions: input.actions,
            cooldown_seconds: input.cooldown_seconds,
            policy: input.policy,
            last_run: None,
        })
        .collect::<Vec<_>>();
    let mut automations = s.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    Ok((StatusCode::CREATED, Json(created)))
}

fn media_automation_preset_inputs(
    preset: &MediaAutomationPresetInput,
    player: Option<String>,
    player_can_control: bool,
) -> Vec<AutomationInput> {
    let label = player.clone().unwrap_or_else(|| "Media".into());
    let restore_key = format!(
        "media_{}",
        label
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase)
            .take(48)
            .collect::<String>()
    );
    let mut inputs = vec![
        AutomationInput {
            name: format!("{label} movie lighting"),
            enabled: true,
            trigger: AutomationTrigger::MediaPlayback {
                device_name: player.clone(),
                state: MediaPlaybackState::Playing,
            },
            conditions: vec![AutomationCondition::SunBelowHorizon { offset_minutes: 0 }],
            actions: vec![AutomationAction::ActivateSceneWithRestore {
                scene_id: preset.scene_id,
                restore_key: restore_key.clone(),
            }],
            cooldown_seconds: 300,
            policy: AutomationPolicy::default(),
        },
        AutomationInput {
            name: format!("Restore lights after {label}"),
            enabled: true,
            trigger: AutomationTrigger::MediaPlayback {
                device_name: player.clone(),
                state: MediaPlaybackState::Stopped,
            },
            conditions: Vec::new(),
            actions: vec![AutomationAction::RestoreScene {
                restore_key: restore_key.clone(),
            }],
            cooldown_seconds: 5,
            policy: AutomationPolicy::default(),
        },
    ];
    if let Some(camera_id) = preset.camera_id.clone() {
        let mut actions = Vec::new();
        if player_can_control {
            actions.push(AutomationAction::ControlMedia {
                device_name: player,
                command: MediaControlAction::Pause,
            });
        }
        if let Some(scene_id) = preset.attention_scene_id {
            actions.push(AutomationAction::ActivateScene { scene_id });
        }
        actions.push(AutomationAction::CreateNotification {
            title: Some("Person detected".into()),
            message: if player_can_control {
                "A person was detected outside. Playback has been paused."
            } else {
                "A person was detected outside. This player does not allow remote pause."
            }
            .into(),
            priority: Some(NotificationPriority::High),
        });
        inputs.push(AutomationInput {
            name: "Pause media for balcony activity".into(),
            enabled: true,
            trigger: AutomationTrigger::CameraEvent {
                camera_id: Some(camera_id),
                kind: Some(CameraEventKind::SmartDetection),
                detection: Some(CameraDetectionKind::Person),
            },
            conditions: vec![AutomationCondition::SunBelowHorizon { offset_minutes: 0 }],
            actions,
            cooldown_seconds: 60,
            policy: AutomationPolicy::default(),
        });
    }
    inputs
}

pub(crate) async fn media_session_command(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(command): Json<MediaCommand>,
) -> Result<StatusCode, StatusCode> {
    let session = s
        .media
        .read()
        .await
        .sessions
        .iter()
        .find(|session| session.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !session.supports_remote_control {
        return Err(StatusCode::CONFLICT);
    }
    if !safe_jellyfin_id(&id) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let config = s.config.load().jellyfin.clone();
    if !config.enabled || config.api_key.trim().is_empty() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let base = config.base_url.trim_end_matches('/');
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut request = match command {
        MediaCommand::PlayPause => client.post(format!("{base}/Sessions/{id}/Playing/PlayPause")),
        MediaCommand::Pause => client.post(format!("{base}/Sessions/{id}/Playing/Pause")),
        MediaCommand::Resume => client.post(format!("{base}/Sessions/{id}/Playing/Unpause")),
        MediaCommand::Stop => client.post(format!("{base}/Sessions/{id}/Playing/Stop")),
        MediaCommand::Next => client.post(format!("{base}/Sessions/{id}/Playing/NextTrack")),
        MediaCommand::Previous => {
            client.post(format!("{base}/Sessions/{id}/Playing/PreviousTrack"))
        }
        MediaCommand::Seek { position_seconds } => {
            let ticks = position_seconds
                .checked_mul(10_000_000)
                .ok_or(StatusCode::BAD_REQUEST)?;
            client
                .post(format!("{base}/Sessions/{id}/Playing/Seek"))
                .query(&[("SeekPositionTicks", ticks)])
        }
        MediaCommand::PlayItem { item_id } => {
            if !safe_jellyfin_id(&item_id)
                || !s
                    .media_library
                    .read()
                    .await
                    .iter()
                    .any(|item| item.id == item_id)
            {
                return Err(StatusCode::NOT_FOUND);
            }
            client
                .post(format!("{base}/Sessions/{id}/Playing"))
                .query(&[("PlayCommand", "PlayNow"), ("ItemIds", item_id.as_str())])
        }
    };
    request = request.header("X-Emby-Token", config.api_key.trim());
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), session = %session.device_name, "Jellyfin rejected a media command");
        return Err(StatusCode::BAD_GATEWAY);
    }
    record_activity(
        &s,
        "media",
        format!("{} received a playback command", session.device_name),
        "A household media control was requested.".into(),
        "Jellyfin accepted the command through its local API.".into(),
    )
    .await;
    let refresh_state = s.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let config = refresh_state.config.load().jellyfin.clone();
        if let Ok(overview) = fetch_overview(&config).await {
            *refresh_state.media.write().await = overview;
            let _ = refresh_state.tx.send(RealtimeEvent::MediaChanged);
        }
    });
    Ok(StatusCode::ACCEPTED)
}

pub(crate) fn safe_jellyfin_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

#[derive(Deserialize)]
pub(crate) struct MediaImageQuery {
    width: Option<u32>,
}

pub(crate) async fn media_item_image(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<MediaImageQuery>,
) -> Result<Response, StatusCode> {
    let session_item = s
        .media
        .read()
        .await
        .sessions
        .iter()
        .any(|session| session.item_id.as_deref() == Some(&id));
    let library_item = s
        .media_library
        .read()
        .await
        .iter()
        .any(|item| item.id == id);
    if !safe_jellyfin_id(&id) || (!session_item && !library_item) {
        return Err(StatusCode::NOT_FOUND);
    }
    let config = s.config.load().jellyfin.clone();
    let width = query.width.unwrap_or(640).clamp(160, 1920);
    let mut request = reqwest::Client::new().get(format!(
        "{}/Items/{id}/Images/Primary?maxWidth={width}&quality=90",
        config.base_url.trim_end_matches('/')
    ));
    request = request.header("X-Emby-Token", config.api_key.trim());
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        return Err(if response.status() == StatusCode::NOT_FOUND {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::BAD_GATEWAY
        });
    }
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, max-age=300")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_preset_builds_sunset_restore_and_camera_attention_routines() {
        let movie_scene = Uuid::new_v4();
        let attention_scene = Uuid::new_v4();
        let inputs = media_automation_preset_inputs(
            &MediaAutomationPresetInput {
                scene_id: movie_scene,
                attention_scene_id: Some(attention_scene),
                device_name: Some("Apple TV".into()),
                camera_id: Some("balcony-camera".into()),
            },
            Some("Apple TV".into()),
            true,
        );
        assert_eq!(inputs.len(), 3);
        assert!(matches!(
            inputs[0].conditions.as_slice(),
            [AutomationCondition::SunBelowHorizon { offset_minutes: 0 }]
        ));
        assert!(matches!(
            inputs[0].actions.as_slice(),
            [AutomationAction::ActivateSceneWithRestore { scene_id, restore_key }]
                if *scene_id == movie_scene && restore_key == "media_appletv"
        ));
        assert!(matches!(
            inputs[1].actions.as_slice(),
            [AutomationAction::RestoreScene { restore_key }]
                if restore_key == "media_appletv"
        ));
        assert!(inputs[2].actions.iter().any(|action| matches!(
            action,
            AutomationAction::ControlMedia {
                command: MediaControlAction::Pause,
                ..
            }
        )));
        assert!(inputs[2].actions.iter().any(|action| matches!(
            action,
            AutomationAction::ActivateScene { scene_id } if *scene_id == attention_scene
        )));
        assert_eq!(inputs[2].cooldown_seconds, 60);
    }
}
