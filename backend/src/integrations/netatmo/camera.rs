use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::{
    CameraChannel, CameraDetectionKind, CameraDevice, CameraEvent, CameraEventKind,
    CameraRecordingMode,
};

use super::mapping::{DeviceSnapshot, address};

pub fn camera(device: &DeviceSnapshot) -> Option<CameraDevice> {
    if !matches!(
        device.model.as_deref(),
        Some("NACamera" | "NOC" | "NDB" | "NPC")
    ) {
        return None;
    }
    let online = device
        .raw
        .get("reachable")
        .and_then(Value::as_bool)
        .or_else(|| {
            device
                .raw
                .get("alim_status")
                .and_then(Value::as_i64)
                .map(|value| value == 2)
        })
        .unwrap_or(false);
    let recording = device
        .raw
        .get("sd_status")
        .and_then(Value::as_i64)
        .is_some_and(|value| value == 1);
    Some(CameraDevice {
        id: address(&device.id),
        name: device.name.clone(),
        model: device.model.clone().unwrap_or_else(|| "Camera".into()),
        integration: "netatmo".into(),
        live_stream_url: None,
        online,
        recording,
        recording_mode: if recording {
            CameraRecordingMode::Detections
        } else {
            CameraRecordingMode::Never
        },
        motion_detection: boolean_state(device.raw.get("monitoring")).unwrap_or(false),
        firmware: device.raw.get("firmware").map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string())
        }),
        ip_address: None,
        network_client_id: None,
        connected_to: Some("Netatmo Connect API".into()),
        connected_to_id: None,
        poe_power_w: None,
        has_smart_detect: false,
        has_package_camera: false,
        has_speaker: false,
        microphone_enabled: false,
        last_seen: timestamp(&device.raw),
        channels: vec![CameraChannel {
            id: 0,
            name: "Snapshot".into(),
            width: 1280,
            height: 720,
            fps: 1,
        }],
    })
}

pub fn camera_event(raw: &Value, devices: &[DeviceSnapshot]) -> Option<CameraEvent> {
    let id = raw
        .get("id")
        .or_else(|| raw.get("event_id"))
        .and_then(Value::as_str)?;
    let camera_id = raw
        .get("camera_id")
        .or_else(|| raw.get("device_id"))
        .and_then(Value::as_str)?;
    let device = devices
        .iter()
        .find(|device| device.id == camera_id && camera(device).is_some())?;
    let event_type = raw
        .get("type")
        .or_else(|| raw.get("event_type"))
        .and_then(Value::as_str)?;
    let (kind, detections) = match event_type {
        "movement" | "motion" => (CameraEventKind::Motion, vec![]),
        "human" | "person" | "face" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Person],
        ),
        "animal" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Animal],
        ),
        "vehicle" | "car" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Vehicle],
        ),
        "package" => (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Package],
        ),
        "doorbell" | "incoming_call" => (CameraEventKind::Doorbell, vec![]),
        "connection" | "on" => (CameraEventKind::CameraConnected, vec![]),
        "disconnection" | "off" => (CameraEventKind::CameraDisconnected, vec![]),
        _ => return None,
    };
    let started_at = raw
        .get("time")
        .or_else(|| raw.get("timestamp"))
        .and_then(Value::as_i64)
        .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
        .unwrap_or_else(Utc::now);
    Some(CameraEvent {
        id: format!("netatmo:{id}"),
        camera_id: Some(address(camera_id)),
        camera_name: Some(device.name.clone()),
        kind,
        detections,
        score: None,
        started_at,
        ended_at: None,
        has_thumbnail: device.raw.get("vpn_url").is_some(),
        has_clip: false,
        source_type: "netatmo".into(),
    })
}

fn timestamp(raw: &Value) -> Option<DateTime<Utc>> {
    raw.get("last_status_store")
        .or_else(|| raw.get("last_seen"))
        .or_else(|| raw.pointer("/dashboard_data/time_utc"))
        .and_then(Value::as_i64)
        .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
}

fn boolean_state(value: Option<&Value>) -> Option<bool> {
    value.and_then(|value| {
        value.as_bool().or_else(|| match value.as_str()? {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        })
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::{CapabilityKind, CapabilityValue};
    use crate::integrations::netatmo::{DeviceFamily, observations};

    #[test]
    fn does_not_create_unknown_camera() {
        let device = DeviceSnapshot {
            id: "x".into(),
            name: "Unknown".into(),
            model: Some("future".into()),
            home_id: None,
            family: DeviceFamily::Module,
            raw: json!({"vpn_url":"https://example.test"}),
        };
        assert!(camera(&device).is_none());
    }

    #[test]
    fn maps_reported_state_without_unadvertised_media_features() {
        let device = DeviceSnapshot {
            id: "camera".into(),
            name: "Garden".into(),
            model: Some("NOC".into()),
            home_id: Some("home".into()),
            family: DeviceFamily::Module,
            raw: json!({"reachable":true,"monitoring":"on","sd_status":1,"siren_status":"no_sound"}),
        };

        let camera = camera(&device).expect("known Netatmo camera");
        assert!(camera.motion_detection);
        assert!(camera.recording);
        assert!(!camera.has_smart_detect);
        assert!(!camera.has_speaker);
        assert!(camera.live_stream_url.is_none());
        assert!(
            observations(&device)
                .iter()
                .any(|value| value.kind == CapabilityKind::GenericBoolean
                    && value.value == CapabilityValue::Boolean(true)
                    && value.writable)
        );
        assert!(
            observations(&device)
                .iter()
                .any(|value| value.kind == CapabilityKind::Siren && !value.writable)
        );
    }
}
