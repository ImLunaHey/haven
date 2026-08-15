use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde_json::Value;

use crate::domain::{CameraDetectionKind, CameraEvent, CameraEventKind};

use super::DeviceSnapshot;

pub(super) fn map_history(value: &Value, devices: &[DeviceSnapshot]) -> Vec<CameraEvent> {
    let by_id = devices
        .iter()
        .map(|device| (device.id.as_str(), device))
        .collect::<HashMap<_, _>>();
    let mut events = value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|event| map_event(event, &by_id))
        .collect::<Vec<_>>();
    events.sort_by_key(|event| event.started_at);
    events.dedup_by(|left, right| left.id == right.id);
    events
}

fn map_event(event: &Value, devices: &HashMap<&str, &DeviceSnapshot>) -> Option<CameraEvent> {
    let id = identifier(event.get("id"))?;
    let device_id = identifier(event.get("doorbot_id"))?;
    let device = devices.get(device_id.as_str())?;
    let kind = text(event.get("kind"))?;
    let started_at = DateTime::parse_from_rfc3339(text(event.get("created_at"))?)
        .ok()?
        .with_timezone(&Utc);
    let duration = event
        .get("duration")
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 3_600.0)
        .map(|seconds| Duration::milliseconds((seconds * 1_000.0).round() as i64));
    let (event_kind, detections) = match kind {
        "ding" => (CameraEventKind::Doorbell, vec![]),
        "motion" => (CameraEventKind::Motion, vec![]),
        "person" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Person],
        ),
        "package" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Package],
        ),
        "on_demand" => (CameraEventKind::System, vec![]),
        _ => return None,
    };
    let has_clip = device.has_recordings
        && matches!(
            text(event.get("recording_status")),
            Some("ready") | Some("available")
        );
    Some(CameraEvent {
        id: format!("ring:{id}"),
        camera_id: Some(super::camera_address(&device_id)),
        camera_name: Some(device.name.clone()),
        kind: event_kind,
        detections,
        score: None,
        started_at,
        ended_at: duration.map(|duration| started_at + duration),
        has_thumbnail: false,
        has_clip,
        source_type: "ring".into(),
    })
}

fn identifier(value: Option<&Value>) -> Option<String> {
    value
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_u64().map(|id| id.to_string()))
        })
        .filter(|value| !value.is_empty() && value.len() <= 100)
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 256)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::ring::map_account;
    use serde_json::json;

    #[test]
    fn maps_entitled_history_to_opaque_camera_events() {
        let devices = map_account(
            &json!({"doorbots":[{"id":12,"description":"Front","kind":"doorbell","features":{"show_recordings":true}}]}),
            &json!([]),
        )
        .unwrap();
        let events = map_history(
            &json!([{"id":900,"doorbot_id":12,"kind":"ding","created_at":"2026-08-15T10:00:00Z","duration":12,"recording_status":"ready"}]),
            &devices,
        );
        assert_eq!(events[0].id, "ring:900");
        assert_eq!(events[0].camera_id.as_deref(), Some("ring:12"));
        assert!(events[0].has_clip);
    }
}
