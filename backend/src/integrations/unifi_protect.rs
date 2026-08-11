use crate::domain::{
    CameraChannel, CameraDetectionKind, CameraDevice, CameraEvent, CameraEventKind,
    CameraRecordingMode, NetworkOverview, ProtectManagementAccess,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;

pub fn parse_cameras(payload: &[u8], network: &NetworkOverview) -> Result<Vec<CameraDevice>> {
    let document: Value =
        serde_json::from_slice(payload).context("invalid UniFi Protect response")?;
    let values = document
        .get("cameras")
        .and_then(Value::as_array)
        .context("UniFi Protect response did not contain cameras")?;
    let mut cameras = values
        .iter()
        .filter_map(|camera| parse_camera(camera, network))
        .collect::<Vec<_>>();
    cameras.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(cameras)
}

pub fn parse_events(payload: &[u8], cameras: &[CameraDevice]) -> Result<Vec<CameraEvent>> {
    let document: Value =
        serde_json::from_slice(payload).context("invalid UniFi Protect events response")?;
    let values = document
        .as_array()
        .context("UniFi Protect events response was not an array")?;
    let mut events = values
        .iter()
        .filter_map(|event| parse_event(event, cameras))
        .collect::<Vec<_>>();
    events.sort_by_key(|event| event.started_at);
    Ok(events)
}

pub fn parse_management_access(payload: &[u8]) -> Result<ProtectManagementAccess> {
    let document: Value =
        serde_json::from_slice(payload).context("invalid UniFi Protect response")?;
    let Some(auth_user_id) = document.get("authUserId").and_then(Value::as_str) else {
        return Ok(ProtectManagementAccess::Unknown);
    };
    let Some(user) = document
        .get("users")
        .and_then(Value::as_array)
        .and_then(|users| {
            users
                .iter()
                .find(|user| string(user, "id").as_deref() == Some(auth_user_id))
        })
    else {
        return Ok(ProtectManagementAccess::Unknown);
    };
    if user.get("isOwner").and_then(Value::as_bool) == Some(true)
        || user.get("isAdmin").and_then(Value::as_bool) == Some(true)
    {
        return Ok(ProtectManagementAccess::Allowed);
    }
    let Some(permissions) = user.get("allPermissions").and_then(Value::as_array) else {
        return Ok(ProtectManagementAccess::Unknown);
    };
    let can_write_camera = permissions
        .iter()
        .filter_map(Value::as_str)
        .any(|permission| {
            let mut parts = permission.split(':');
            parts.next() == Some("camera")
                && parts
                    .next()
                    .is_some_and(|actions| actions.split(',').any(|action| action == "write"))
        });
    Ok(if can_write_camera {
        ProtectManagementAccess::Allowed
    } else {
        ProtectManagementAccess::Denied
    })
}

fn parse_event(event: &Value, cameras: &[CameraDevice]) -> Option<CameraEvent> {
    let id = string(event, "id")?;
    let source_type = string(event, "type")?;
    let camera_id = string(event, "camera");
    let camera_name = camera_id.as_ref().and_then(|id| {
        cameras
            .iter()
            .find(|camera| camera.id == *id)
            .map(|camera| camera.name.clone())
    });
    let kind = event_kind(&source_type);
    let media_event = matches!(
        kind,
        CameraEventKind::Motion | CameraEventKind::SmartDetection | CameraEventKind::Doorbell
    );
    let detections = event
        .get("smartDetectTypes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(detection_kind)
        .collect();
    let started_at = event
        .get("start")
        .and_then(Value::as_i64)
        .and_then(DateTime::<Utc>::from_timestamp_millis)?;
    let ended_at = event
        .get("end")
        .and_then(Value::as_i64)
        .and_then(DateTime::<Utc>::from_timestamp_millis);
    let has_thumbnail = media_event
        && event
            .get("thumbnail")
            .and_then(Value::as_str)
            .is_some_and(|thumbnail| !thumbnail.is_empty());
    Some(CameraEvent {
        id,
        camera_id,
        camera_name,
        kind,
        detections,
        score: event
            .get("score")
            .and_then(Value::as_f64)
            .filter(|score| score.is_finite() && *score > 0.0),
        started_at,
        ended_at,
        has_thumbnail,
        has_clip: media_event && ended_at.is_some(),
        source_type,
    })
}

fn event_kind(value: &str) -> CameraEventKind {
    match value {
        "motion" => CameraEventKind::Motion,
        "smartDetectZone" | "smartDetectLine" | "smartAudioDetect" => {
            CameraEventKind::SmartDetection
        }
        "ring" => CameraEventKind::Doorbell,
        "cameraConnected" => CameraEventKind::CameraConnected,
        "disconnect" | "cameraDisconnected" => CameraEventKind::CameraDisconnected,
        "update" => CameraEventKind::CameraUpdate,
        _ => CameraEventKind::System,
    }
}

fn detection_kind(value: &str) -> CameraDetectionKind {
    match value {
        "person" => CameraDetectionKind::Person,
        "vehicle" => CameraDetectionKind::Vehicle,
        "animal" => CameraDetectionKind::Animal,
        "package" => CameraDetectionKind::Package,
        "alrmSmoke" => CameraDetectionKind::SmokeAlarm,
        "alrmCmonx" => CameraDetectionKind::CarbonMonoxideAlarm,
        "alrmBabyCry" => CameraDetectionKind::BabyCry,
        _ => CameraDetectionKind::Other,
    }
}

fn parse_camera(camera: &Value, network: &NetworkOverview) -> Option<CameraDevice> {
    let id = camera.get("id")?.as_str()?.to_owned();
    let name = string(camera, "name")
        .or_else(|| string(camera, "marketName"))
        .unwrap_or_else(|| "UniFi camera".into());
    let model = string(camera, "marketName")
        .or_else(|| string(camera, "type"))
        .unwrap_or_else(|| "UniFi Protect camera".into());
    let mac = string(camera, "mac").map(|value| normalize_address(&value));
    let ip_address = string(camera, "host");
    let network_client = network.clients.iter().find(|client| {
        mac.as_deref()
            .is_some_and(|mac| normalize_address(&client.id) == mac)
            || ip_address
                .as_deref()
                .is_some_and(|ip| client.ip_address.as_deref() == Some(ip))
    });
    let poe_power_w = network_client.and_then(|client| {
        let infrastructure = network
            .devices
            .iter()
            .find(|device| Some(device.id.as_str()) == client.connected_to_id.as_deref())?;
        infrastructure
            .ports
            .iter()
            .find(|port| port.client_name.as_deref() == Some(client.name.as_str()))
            .and_then(|port| port.poe_power_w)
    });
    let channels = camera
        .get("channels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|channel| {
            Some(CameraChannel {
                id: u8::try_from(channel.get("id")?.as_u64()?).ok()?,
                name: channel.get("name")?.as_str()?.to_owned(),
                width: u32::try_from(channel.get("width")?.as_u64()?).ok()?,
                height: u32::try_from(channel.get("height")?.as_u64()?).ok()?,
                fps: u16::try_from(channel.get("fps")?.as_u64()?).ok()?,
            })
        })
        .collect();
    Some(CameraDevice {
        id,
        name,
        model,
        integration: "unifi_protect".into(),
        live_stream_url: None,
        online: camera
            .get("isConnected")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| string(camera, "state").as_deref() == Some("CONNECTED")),
        recording: camera
            .get("isRecording")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        recording_mode: match camera
            .pointer("/recordingSettings/mode")
            .and_then(Value::as_str)
        {
            Some("always") => CameraRecordingMode::Always,
            Some("detections") => CameraRecordingMode::Detections,
            _ => CameraRecordingMode::Never,
        },
        motion_detection: camera
            .pointer("/recordingSettings/enableMotionDetection")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        firmware: string(camera, "firmwareVersion"),
        ip_address,
        network_client_id: network_client.map(|client| client.id.clone()),
        connected_to: network_client.and_then(|client| client.connected_to.clone()),
        connected_to_id: network_client.and_then(|client| client.connected_to_id.clone()),
        poe_power_w,
        has_smart_detect: camera
            .pointer("/featureFlags/hasSmartDetect")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        has_package_camera: camera
            .pointer("/featureFlags/hasPackageCamera")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        has_speaker: camera
            .get("hasSpeaker")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        microphone_enabled: camera
            .get("isMicEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        last_seen: camera
            .get("lastSeen")
            .and_then(Value::as_i64)
            .and_then(DateTime::<Utc>::from_timestamp_millis),
        channels,
    })
}

fn string(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

fn normalize_address(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{NetworkClient, NetworkInfrastructure, NetworkPort};

    #[test]
    fn parses_and_reconciles_protect_camera_with_network_identity_and_poe() {
        let network = NetworkOverview {
            generated_at: Utc::now(),
            status: "connected".into(),
            devices: vec![NetworkInfrastructure {
                id: "switch".into(),
                name: "Lounge switch".into(),
                model: "USW".into(),
                kind: "switch".into(),
                ip_address: None,
                online: true,
                firmware: None,
                uptime_seconds: None,
                client_count: 1,
                poe_power_w: 4.2,
                download_bps: 0.0,
                upload_bps: 0.0,
                ports: vec![NetworkPort {
                    index: 1,
                    name: "Camera".into(),
                    up: true,
                    speed_mbps: Some(100),
                    poe_power_w: Some(4.2),
                    poe_enabled: true,
                    client_name: Some("Balcony camera".into()),
                }],
            }],
            clients: vec![NetworkClient {
                id: "AA:BB:CC:DD:EE:FF".into(),
                name: "Balcony camera".into(),
                vendor: Some("Ubiquiti".into()),
                ip_address: Some("10.0.0.10".into()),
                connection: "wired".into(),
                network: Some("Default".into()),
                connected_to: Some("Lounge switch".into()),
                connected_to_id: Some("switch".into()),
                signal_dbm: None,
                uptime_seconds: Some(60),
                download_bps: 0.0,
                upload_bps: 0.0,
            }],
            total_poe_power_w: 4.2,
            download_bps: 0.0,
            upload_bps: 0.0,
        };
        let payload = br#"{"cameras":[{"id":"camera","name":"Balcony camera","marketName":"G5 Flex","mac":"AABBCCDDEEFF","host":"10.0.0.10","isConnected":true,"isRecording":true,"isMicEnabled":true,"recordingSettings":{"mode":"detections","enableMotionDetection":true},"featureFlags":{"hasSmartDetect":true},"channels":[{"id":0,"name":"High","width":2688,"height":1512,"fps":30}]}]}"#;
        let cameras = parse_cameras(payload, &network).expect("valid Protect payload");
        assert_eq!(cameras.len(), 1);
        assert_eq!(
            cameras[0].network_client_id.as_deref(),
            Some("AA:BB:CC:DD:EE:FF")
        );
        assert_eq!(cameras[0].connected_to.as_deref(), Some("Lounge switch"));
        assert_eq!(cameras[0].poe_power_w, Some(4.2));
        assert!(cameras[0].has_smart_detect);
        assert_eq!(cameras[0].recording_mode, CameraRecordingMode::Detections);
        assert!(cameras[0].motion_detection);
        assert_eq!(cameras[0].channels[0].width, 2688);
    }

    #[test]
    fn parses_smart_detection_events_without_protocol_leaking_into_the_domain() {
        let cameras = vec![CameraDevice {
            id: "camera".into(),
            name: "Balcony camera".into(),
            model: "G5 Flex".into(),
            integration: "unifi_protect".into(),
            live_stream_url: None,
            online: true,
            recording: true,
            recording_mode: CameraRecordingMode::Detections,
            motion_detection: true,
            firmware: None,
            ip_address: None,
            network_client_id: None,
            connected_to: None,
            connected_to_id: None,
            poe_power_w: None,
            has_smart_detect: true,
            has_package_camera: false,
            has_speaker: false,
            microphone_enabled: true,
            last_seen: None,
            channels: vec![],
        }];
        let payload = br#"[{"id":"event","type":"smartDetectZone","camera":"camera","start":1786190920008,"end":1786190925008,"score":92,"thumbnail":"e-event","smartDetectTypes":["person","animal"]}]"#;
        let events = parse_events(payload, &cameras).expect("valid Protect events");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].kind, CameraEventKind::SmartDetection);
        assert_eq!(events[0].camera_name.as_deref(), Some("Balcony camera"));
        assert_eq!(
            events[0].detections,
            vec![CameraDetectionKind::Person, CameraDetectionKind::Animal]
        );
        assert!(events[0].has_thumbnail);
        assert!(events[0].has_clip);
    }

    #[test]
    fn reads_camera_management_permission_for_the_authenticated_protect_user() {
        let denied = br#"{"authUserId":"user","users":[{"id":"user","allPermissions":["camera:read,readmedia,readlive:*"]}]}"#;
        assert_eq!(
            parse_management_access(denied).expect("valid bootstrap"),
            ProtectManagementAccess::Denied
        );
        let allowed = br#"{"authUserId":"user","users":[{"id":"user","allPermissions":["camera:read,write:*"]}]}"#;
        assert_eq!(
            parse_management_access(allowed).expect("valid bootstrap"),
            ProtectManagementAccess::Allowed
        );
    }
}
