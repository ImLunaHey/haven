use super::{ApiError, client, player, refresh};
use crate::{
    AppState, SonosAlarmEnabledInput, SonosAlarmInput, SonosAlarmSourceInput, SonosAlarmSummary,
    integrations::sonos,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

pub(crate) async fn create_alarm(
    State(state): State<AppState>,
    Json(input): Json<SonosAlarmInput>,
) -> Result<(StatusCode, Json<SonosAlarmSummary>), ApiError> {
    let (device, spec) = spec(&state, input, None).await?;
    let id = sonos::save_alarm(&client(&state)?, &device, None, &spec)
        .await
        .map_err(protocol_error)?;
    refresh(&state).await;
    let summary = summary(&state, id).await?;
    Ok((StatusCode::CREATED, Json(summary)))
}

pub(crate) async fn update_alarm(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(input): Json<SonosAlarmInput>,
) -> Result<Json<SonosAlarmSummary>, ApiError> {
    let alarm = state
        .sonos
        .alarms()
        .await
        .into_iter()
        .find(|alarm| alarm.id == id)
        .ok_or((StatusCode::NOT_FOUND, "Sonos alarm not found".into()))?;
    let (device, spec) = spec(&state, input, Some(&alarm)).await?;
    sonos::save_alarm(&client(&state)?, &device, Some(id), &spec)
        .await
        .map_err(protocol_error)?;
    refresh(&state).await;
    Ok(Json(summary(&state, id).await?))
}

pub(crate) async fn delete_alarm(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    let alarm = state
        .sonos
        .alarms()
        .await
        .into_iter()
        .find(|alarm| alarm.id == id)
        .ok_or((StatusCode::NOT_FOUND, "Sonos alarm not found".into()))?;
    let device = player(&state, &format!("sonos:{}", alarm.room_uid)).await?;
    sonos::destroy_alarm(&client(&state)?, &device, id)
        .await
        .map_err(protocol_error)?;
    refresh(&state).await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn set_alarm_enabled(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(input): Json<SonosAlarmEnabledInput>,
) -> Result<Json<SonosAlarmSummary>, ApiError> {
    let alarm = state
        .sonos
        .alarms()
        .await
        .into_iter()
        .find(|alarm| alarm.id == id)
        .ok_or((StatusCode::NOT_FOUND, "Sonos alarm not found".into()))?;
    let device = player(&state, &format!("sonos:{}", alarm.room_uid)).await?;
    let spec = enabled_spec(&alarm, input.enabled);
    sonos::save_alarm(&client(&state)?, &device, Some(id), &spec)
        .await
        .map_err(protocol_error)?;
    refresh(&state).await;
    Ok(Json(summary(&state, id).await?))
}

fn enabled_spec(alarm: &sonos::SonosAlarm, enabled: bool) -> sonos::SonosAlarmSpec {
    sonos::SonosAlarmSpec {
        start_time: alarm.start_time.clone(),
        duration: alarm.duration.clone(),
        recurrence: alarm.recurrence.clone(),
        enabled,
        room_uid: alarm.room_uid.clone(),
        program_uri: alarm.program_uri.clone(),
        program_metadata: alarm.program_metadata.clone(),
        play_mode: alarm.play_mode.clone(),
        volume: alarm.volume,
        include_linked_zones: alarm.include_linked_zones,
    }
}

async fn spec(
    state: &AppState,
    input: SonosAlarmInput,
    existing: Option<&sonos::SonosAlarm>,
) -> Result<(crate::integrations::upnp::UpnpDevice, sonos::SonosAlarmSpec), ApiError> {
    let device = player(state, &input.player_id).await?;
    let (program_uri, program_metadata) = match input.source {
        SonosAlarmSourceInput::Chime => ("x-rincon-buzzer:0".into(), String::new()),
        SonosAlarmSourceInput::Favorite { favorite_id } => {
            let favorite = state
                .sonos
                .favorites()
                .await
                .into_iter()
                .find(|favorite| favorite.id == favorite_id)
                .ok_or((StatusCode::NOT_FOUND, "Sonos favourite not found".into()))?;
            (favorite.uri, favorite.metadata)
        }
        SonosAlarmSourceInput::Existing => existing
            .map(|alarm| (alarm.program_uri.clone(), alarm.program_metadata.clone()))
            .ok_or((
                StatusCode::UNPROCESSABLE_ENTITY,
                "An existing Sonos source can only be kept while editing".into(),
            ))?,
    };
    let room_uid = sonos::address(&device.udn)
        .and_then(|address| address.strip_prefix("sonos:").map(str::to_owned))
        .ok_or((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Sonos player identity".into(),
        ))?;
    Ok((
        device,
        sonos::SonosAlarmSpec {
            start_time: input.start_time,
            duration: input.duration.unwrap_or_default(),
            recurrence: input.recurrence.to_ascii_uppercase(),
            enabled: input.enabled,
            room_uid,
            program_uri,
            program_metadata,
            play_mode: input.play_mode.to_ascii_uppercase(),
            volume: input.volume,
            include_linked_zones: input.include_linked_zones,
        },
    ))
}

async fn summary(state: &AppState, id: u32) -> Result<SonosAlarmSummary, ApiError> {
    let alarms = state.sonos.alarms().await;
    let favorites = state.sonos.favorites().await;
    alarms
        .iter()
        .find(|alarm| alarm.id == id)
        .map(|alarm| super::overview::alarm_summary(alarm, &favorites))
        .ok_or((
            StatusCode::BAD_GATEWAY,
            "Sonos did not return the saved alarm".into(),
        ))
}

fn protocol_error(error: anyhow::Error) -> ApiError {
    tracing::warn!(%error, "Sonos alarm request failed");
    (
        StatusCode::BAD_GATEWAY,
        "The Sonos system rejected the alarm".into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabling_an_alarm_preserves_its_program_and_schedule() {
        let alarm = sonos::SonosAlarm {
            id: 8,
            start_time: "06:45:00".into(),
            duration: "01:00:00".into(),
            recurrence: "WEEKDAYS".into(),
            enabled: false,
            room_uid: "RINCON_A".into(),
            program_uri: "x-rincon-cpcontainer:0006206cplaylist".into(),
            program_metadata: "favourite metadata".into(),
            play_mode: "SHUFFLE_NOREPEAT".into(),
            volume: 22,
            include_linked_zones: true,
        };

        let spec = enabled_spec(&alarm, true);

        assert!(spec.enabled);
        assert_eq!(spec.start_time, alarm.start_time);
        assert_eq!(spec.program_uri, alarm.program_uri);
        assert_eq!(spec.program_metadata, alarm.program_metadata);
        assert_eq!(spec.play_mode, alarm.play_mode);
        assert_eq!(spec.volume, alarm.volume);
        assert!(spec.include_linked_zones);
    }
}
