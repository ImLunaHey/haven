use crate::{AppState, storage};
use std::time::Duration;

pub(crate) async fn checkpoint_platform(state: AppState) {
    let Some(pool) = state.pool.clone() else {
        return;
    };
    let mut interval = tokio::time::interval(Duration::from_secs(10));
    loop {
        interval.tick().await;
        let snapshot = capture_snapshot(&state).await;
        if let Err(error) = storage::save(&pool, &snapshot).await {
            tracing::warn!(%error, "platform checkpoint failed");
        }
    }
}

async fn capture_snapshot(state: &AppState) -> storage::PlatformSnapshot {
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
