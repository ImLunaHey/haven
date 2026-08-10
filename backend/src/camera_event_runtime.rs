use crate::{
    AppState,
    camera_automation_runtime::evaluate_camera_event,
    domain::{CameraEvent, RealtimeEvent},
};
use std::{collections::HashMap, sync::atomic::Ordering};

pub(crate) async fn reconcile_camera_events(state: &AppState, mut incoming: Vec<CameraEvent>) {
    incoming.sort_by_key(|event| event.started_at);
    if incoming.len() > 500 {
        incoming.drain(..incoming.len() - 500);
    }
    let previous = state
        .camera_events
        .read()
        .await
        .iter()
        .map(|event| (event.id.clone(), event.clone()))
        .collect::<HashMap<_, _>>();
    let initialized = state
        .protect_events_initialized
        .swap(true, Ordering::AcqRel);
    let new_events = incoming
        .iter()
        .filter(|event| !previous.contains_key(&event.id))
        .cloned()
        .collect::<Vec<_>>();
    let changed = incoming
        .iter()
        .any(|event| previous.get(&event.id) != Some(event))
        || previous.len() != incoming.len();
    *state.camera_events.write().await = incoming.into();

    persist_camera_events(state).await;
    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
    if initialized {
        publish_new_events(state, new_events).await;
    }
}

async fn persist_camera_events(state: &AppState) {
    let Some(pool) = &state.pool else {
        return;
    };
    let stored_events = state
        .camera_events
        .read()
        .await
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    for event in &stored_events {
        let kind = serde_json::to_value(&event.kind)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_else(|| "system".into());
        let detections = serde_json::to_value(&event.detections)
            .unwrap_or_else(|_| serde_json::Value::Array(vec![]));
        if let Err(error) = sqlx::query(
            "INSERT INTO camera_events (id,camera_id,camera_name,kind,detections,score,started_at,ended_at,has_thumbnail,has_clip,source_type) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT (id) DO UPDATE SET camera_name=EXCLUDED.camera_name,kind=EXCLUDED.kind,detections=EXCLUDED.detections,score=EXCLUDED.score,ended_at=EXCLUDED.ended_at,has_thumbnail=EXCLUDED.has_thumbnail,has_clip=EXCLUDED.has_clip,source_type=EXCLUDED.source_type",
        )
        .bind(&event.id)
        .bind(&event.camera_id)
        .bind(&event.camera_name)
        .bind(kind)
        .bind(detections)
        .bind(event.score)
        .bind(event.started_at)
        .bind(event.ended_at)
        .bind(event.has_thumbnail)
        .bind(event.has_clip)
        .bind(&event.source_type)
        .execute(pool)
        .await
        {
            tracing::warn!(%error, event_id = %event.id, "camera event persistence failed");
        }
    }
}

async fn publish_new_events(state: &AppState, events: Vec<CameraEvent>) {
    for event in events {
        let _ = state.tx.send(RealtimeEvent::CameraEventCreated {
            event: event.clone(),
        });
        evaluate_camera_event(state, &event).await;
    }
}
