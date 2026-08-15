use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::domain::{CameraDetectionKind, CameraEvent, CameraEventKind};

use super::mapping::{DeviceSnapshot, device_address};

pub fn camera_events(payloads: &[Value], devices: &[DeviceSnapshot]) -> Vec<CameraEvent> {
    let mut events = payloads
        .iter()
        .filter_map(|payload| event(payload, devices))
        .collect::<Vec<_>>();
    events.sort_by_key(|event| event.started_at);
    events.dedup_by(|left, right| left.id == right.id);
    events
}

fn event(payload: &Value, devices: &[DeviceSnapshot]) -> Option<CameraEvent> {
    let resource = payload
        .pointer("/resourceUpdate/name")
        .or_else(|| payload.get("resource"))?
        .as_str()?;
    let device = devices.iter().find(|device| device.name == resource)?;
    let event_traits = payload.pointer("/resourceUpdate/events")?.as_object()?;
    let (kind, detections, details) = if let Some((_, details)) = event_traits
        .iter()
        .find(|(key, _)| key.ends_with("DoorbellChime.Chime"))
    {
        (CameraEventKind::Doorbell, vec![], details)
    } else if let Some((_, details)) = event_traits
        .iter()
        .find(|(key, _)| key.ends_with("CameraPerson.Person"))
    {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Person],
            details,
        )
    } else if let Some((_, details)) = event_traits
        .iter()
        .find(|(key, _)| key.ends_with("CameraMotion.Motion"))
    {
        (CameraEventKind::Motion, vec![], details)
    } else if let Some((_, details)) = event_traits
        .iter()
        .find(|(key, _)| key.ends_with("CameraSound.Sound"))
    {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Other],
            details,
        )
    } else {
        return None;
    };
    let provider_event_id = details
        .get("eventId")
        .and_then(Value::as_str)
        .or_else(|| payload.get("eventId").and_then(Value::as_str))?;
    if provider_event_id.is_empty() {
        return None;
    }
    let started_at = payload
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc))?;
    Some(CameraEvent {
        id: format!("nest:{provider_event_id}"),
        camera_id: Some(device_address(device.id())),
        camera_name: Some(device.display_name()),
        kind,
        detections,
        score: None,
        started_at,
        ended_at: None,
        has_thumbnail: device
            .traits
            .contains_key("sdm.devices.traits.CameraEventImage"),
        has_clip: false,
        source_type: "nest".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_person_event_with_opaque_identity() {
        let device = serde_json::from_value(json!({
            "name":"enterprises/a/devices/camera-1",
            "type":"sdm.devices.types.CAMERA",
            "traits":{"sdm.devices.traits.CameraEventImage":{},"sdm.devices.traits.Info":{"customName":"Porch"}}
        })).unwrap();
        let payload = json!({
            "eventId":"event-1",
            "timestamp":"2026-01-02T03:04:05Z",
            "resourceUpdate":{"name":"enterprises/a/devices/camera-1","events":{"sdm.devices.events.CameraPerson.Person":{"eventId":"event-1"}}}
        });
        let events = camera_events(&[payload], &[device]);
        assert_eq!(events[0].id, "nest:event-1");
        assert_eq!(events[0].camera_id.as_deref(), Some("nest:camera-1"));
        assert_eq!(events[0].detections, vec![CameraDetectionKind::Person]);
        assert!(events[0].has_thumbnail);
    }
}
