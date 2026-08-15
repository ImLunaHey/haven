use crate::{
    AppState,
    camera_automation_runtime::evaluate_camera_event,
    domain::{CameraEvent, RealtimeEvent},
};
use std::{
    collections::{HashMap, HashSet},
    sync::atomic::Ordering,
};

pub(crate) async fn reconcile_camera_events(state: &AppState, mut incoming: Vec<CameraEvent>) {
    let previous = state
        .camera_events
        .read()
        .await
        .iter()
        .map(|event| (event.id.clone(), event.clone()))
        .collect::<HashMap<_, _>>();
    incoming = merge_protect_events(incoming, &previous);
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

fn merge_protect_events(
    mut incoming: Vec<CameraEvent>,
    previous: &HashMap<String, CameraEvent>,
) -> Vec<CameraEvent> {
    let incoming_ids = incoming
        .iter()
        .map(|event| event.id.clone())
        .collect::<HashSet<_>>();
    incoming.extend(
        previous
            .values()
            .filter(|event| {
                event.source_type == "onvif" && !incoming_ids.contains(event.id.as_str())
            })
            .cloned(),
    );
    incoming.sort_by_key(|event| event.started_at);
    if incoming.len() > 500 {
        incoming.drain(..incoming.len() - 500);
    }
    incoming
}

pub(crate) async fn record_camera_event(state: &AppState, event: CameraEvent) {
    let inserted = {
        let mut events = state.camera_events.write().await;
        if events.iter().any(|candidate| candidate.id == event.id) {
            false
        } else {
            events.push_back(event.clone());
            while events.len() > 500 {
                events.pop_front();
            }
            true
        }
    };
    if !inserted {
        return;
    }
    persist_event(state, &event).await;
    let _ = state.tx.send(RealtimeEvent::CameraEventCreated {
        event: event.clone(),
    });
    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    evaluate_camera_event(state, &event).await;
}

pub(crate) async fn seed_camera_events(state: &AppState, incoming: Vec<CameraEvent>) {
    let mut inserted = Vec::new();
    {
        let mut events = state.camera_events.write().await;
        let existing = events
            .iter()
            .map(|event| event.id.clone())
            .collect::<HashSet<_>>();
        for event in incoming {
            if !existing.contains(&event.id) {
                inserted.push(event.clone());
                events.push_back(event);
            }
        }
        while events.len() > 500 {
            events.pop_front();
        }
    }
    for event in &inserted {
        persist_event(state, event).await;
    }
    if !inserted.is_empty() {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
}

async fn persist_camera_events(state: &AppState) {
    if state.pool.is_none() {
        return;
    }
    let stored_events = state
        .camera_events
        .read()
        .await
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    for event in &stored_events {
        persist_event(state, event).await;
    }
}

async fn persist_event(state: &AppState, event: &CameraEvent) {
    let Some(pool) = &state.pool else {
        return;
    };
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

async fn publish_new_events(state: &AppState, events: Vec<CameraEvent>) {
    for event in events {
        let _ = state.tx.send(RealtimeEvent::CameraEventCreated {
            event: event.clone(),
        });
        evaluate_camera_event(state, &event).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CameraEventKind;
    use chrono::{TimeZone, Utc};

    fn event(id: &str, source_type: &str, second: u32) -> CameraEvent {
        CameraEvent {
            id: id.into(),
            camera_id: Some("camera".into()),
            camera_name: Some("Camera".into()),
            kind: CameraEventKind::Motion,
            detections: vec![],
            score: None,
            started_at: Utc
                .with_ymd_and_hms(2026, 8, 11, 0, 0, second)
                .single()
                .expect("test timestamp is valid"),
            ended_at: None,
            has_thumbnail: false,
            has_clip: false,
            source_type: source_type.into(),
        }
    }

    #[test]
    fn protect_reconciliation_preserves_native_onvif_events() {
        let onvif = event("native", "onvif", 1);
        let stale_protect = event("stale-protect", "motion", 2);
        let previous = [onvif.clone(), stale_protect]
            .into_iter()
            .map(|event| (event.id.clone(), event))
            .collect();

        let merged = merge_protect_events(vec![event("current-protect", "motion", 3)], &previous);

        assert_eq!(
            merged
                .iter()
                .map(|event| event.id.as_str())
                .collect::<Vec<_>>(),
            vec!["native", "current-protect"]
        );
    }
}
