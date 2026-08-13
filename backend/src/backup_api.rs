use crate::{
    AppState, BackupBundle, BackupSummary, backup_validation::validate_backup,
    domain::RealtimeEvent, history::HistoryPoint, storage,
};
use axum::{
    Json,
    extract::State,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::Utc;

const EXPORT_HISTORY_QUERY: &str = "SELECT capability_id, recorded_at AS timestamp, value FROM sensor_history ORDER BY recorded_at";
const RESTORE_HISTORY_QUERY: &str =
    "INSERT INTO sensor_history (capability_id,recorded_at,value) VALUES ($1,$2,$3)";

pub(crate) async fn export_backup(State(state): State<AppState>) -> Response {
    let bundle = BackupBundle {
        format: "haven-backup".into(),
        version: 1,
        created_at: Utc::now(),
        snapshot: platform_snapshot(&state).await,
        history: export_history(&state).await,
    };
    let mut response = Json(bundle).into_response();
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=haven-backup.json"),
    );
    response
}

async fn export_history(state: &AppState) -> Vec<HistoryPoint> {
    let Some(pool) = &state.pool else {
        return state.history.read().await.iter().cloned().collect();
    };
    match sqlx::query_as::<_, HistoryPoint>(EXPORT_HISTORY_QUERY)
        .fetch_all(pool)
        .await
    {
        Ok(history) => history,
        Err(error) => {
            tracing::warn!(%error, "could not export persisted history; using memory buffer");
            state.history.read().await.iter().cloned().collect()
        }
    }
}

pub(crate) async fn restore_backup(
    State(state): State<AppState>,
    Json(bundle): Json<BackupBundle>,
) -> Result<Json<BackupSummary>, StatusCode> {
    validate_backup(&bundle)?;
    persist_backup(&state, &bundle).await?;
    let summary = backup_summary(&bundle);
    apply_backup(&state, bundle).await;
    let _ = state.tx.send(RealtimeEvent::PlatformRestored {
        timestamp: summary.restored_at,
    });
    Ok(Json(summary))
}

async fn persist_backup(state: &AppState, bundle: &BackupBundle) -> Result<(), StatusCode> {
    let Some(pool) = &state.pool else {
        return Ok(());
    };
    storage::save(pool, &bundle.snapshot)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "backup restore persistence failed");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let mut transaction = pool.begin().await.map_err(internal_backup_error)?;
    sqlx::query("DELETE FROM sensor_history")
        .execute(&mut *transaction)
        .await
        .map_err(internal_backup_error)?;
    for point in &bundle.history {
        sqlx::query(RESTORE_HISTORY_QUERY)
            .bind(point.capability_id)
            .bind(point.timestamp)
            .bind(point.value)
            .execute(&mut *transaction)
            .await
            .map_err(internal_backup_error)?;
    }
    transaction.commit().await.map_err(internal_backup_error)
}

fn internal_backup_error(error: sqlx::Error) -> StatusCode {
    tracing::warn!(%error, "backup history restore failed");
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn apply_backup(state: &AppState, bundle: BackupBundle) {
    let snapshot = bundle.snapshot;
    *state.home.write().await = snapshot.home;
    *state.scenes.write().await = snapshot.scenes;
    *state.automations.write().await = snapshot.automations;
    *state.runs.write().await = snapshot.runs;
    *state.notifications.write().await = snapshot.notifications;
    *state.activity.write().await = snapshot.activity;
    *state.calendar.write().await = snapshot.calendar;
    *state.todos.write().await = snapshot.todos;
    *state.scene_restore_points.write().await = snapshot.scene_restore_points;
    *state.certifications.write().await = snapshot.certifications;
    *state.pending_automations.write().await = snapshot.pending_automations;
    *state.energy_tariff.write().await = snapshot.energy_tariff;
    *state.history.write().await = bundle.history.into_iter().collect();
    if let Some(context) = snapshot.context {
        *state.context.write().await = context;
    }
}

fn backup_summary(bundle: &BackupBundle) -> BackupSummary {
    BackupSummary {
        restored_at: Utc::now(),
        rooms: bundle.snapshot.home.rooms.len(),
        devices: bundle
            .snapshot
            .home
            .rooms
            .iter()
            .map(|room| room.devices.len())
            .sum(),
        automations: bundle.snapshot.automations.len(),
        scenes: bundle.snapshot.scenes.len(),
        history_points: bundle.history.len(),
    }
}

pub(crate) async fn platform_snapshot(state: &AppState) -> storage::PlatformSnapshot {
    storage::PlatformSnapshot {
        home: state.home.read().await.clone(),
        scenes: state.scenes.read().await.clone(),
        automations: state.automations.read().await.clone(),
        runs: state.runs.read().await.clone(),
        notifications: state.notifications.read().await.clone(),
        activity: state.activity.read().await.clone(),
        context: Some(state.context.read().await.clone()),
        calendar: state.calendar.read().await.clone(),
        todos: state.todos.read().await.clone(),
        scene_restore_points: state.scene_restore_points.read().await.clone(),
        certifications: state.certifications.read().await.clone(),
        pending_automations: state.pending_automations.read().await.clone(),
        energy_tariff: state.energy_tariff.read().await.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_history_uses_the_persisted_recording_timestamp() {
        assert!(EXPORT_HISTORY_QUERY.contains("recorded_at AS timestamp"));
        assert!(RESTORE_HISTORY_QUERY.contains("recorded_at"));
        assert!(!RESTORE_HISTORY_QUERY.contains(",timestamp,"));
    }
}
