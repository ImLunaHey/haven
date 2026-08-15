use super::*;
use serde_json::json;

#[test]
fn maps_nvr_channels_and_optional_camera_features() {
    let host = vec![
        json!({"cmd":"GetChannelstatus","code":0,"value":{"count":1,"status":[{"channel":0,"online":1,"name":"Front door","typeInfo":"Video Doorbell WiFi","uid":"abc"}]}}),
        json!({"cmd":"GetDevInfo","code":0,"value":{"DevInfo":{"name":"NVR","model":"RLN8","firmVer":"v3","channelNum":8}}}),
    ];
    let state = vec![
        json!({"cmd":"GetMdState","code":0,"value":{"state":1}}),
        json!({"cmd":"GetAiState","code":0,"value":{"channel":0,"people":{"support":1,"alarm_state":1},"vehicle":{"support":1,"alarm_state":0}}}),
        json!({"cmd":"GetBatteryInfo","code":0,"value":{"Battery":{"batteryPercent":72,"chargeStatus":1}}}),
        json!({"cmd":"GetWhiteLed","code":0,"value":{"WhiteLed":{"channel":0,"state":1,"bright":80}}}),
        json!({"cmd":"GetAudioAlarmV20","code":0,"value":{"Audio":{"enable":1}}}),
        json!({"cmd":"GetEvents","code":0,"value":{"channel":0,"md":{"support":1,"alarm_state":1},"visitor":{"support":1,"alarm_state":1},"ai":{"people":{"support":1,"alarm_state":1}}}}),
        json!({"cmd":"GetRecV20","code":0,"value":{"Rec":{"scheduleEnable":1}}}),
    ];
    let snapshot = snapshot("Configured", &host, &[(0, state)]).expect("snapshot");
    assert_eq!(snapshot.channels[0].name, "Front door");
    assert_eq!(snapshot.channels[0].uid.as_deref(), Some("abc"));
    assert!(snapshot.channels[0].has_smart_detect);
    assert!(snapshot.channels[0].recording);
    assert!(snapshot.channels[0].visitor);
    assert_eq!(snapshot.channels[0].detections, vec!["people"]);
    assert_eq!(
        camera_address("nvr", 0, snapshot.channels[0].uid.as_deref()),
        "reolink:nvr:uid-abc"
    );
    assert!(
        snapshot.channels[0]
            .observations
            .iter()
            .any(|item| item.kind == CapabilityKind::Battery)
    );
    assert!(
        snapshot.channels[0]
            .observations
            .iter()
            .any(|item| item.kind == CapabilityKind::Switch && item.writable)
    );
}

#[test]
fn builds_safe_native_commands() {
    assert_eq!(
        command(
            2,
            &CapabilityKind::Switch,
            "Floodlight",
            &CapabilityValue::Boolean(true),
            &[]
        ),
        Some(json!({"cmd":"SetWhiteLed","param":{"WhiteLed":{"channel":2,"state":1}}}))
    );
    assert_eq!(
        ptz_command(
            2,
            &[
                json!({"cmd":"GetPtzPreset","code":0,"value":{"PtzPreset":[{"enable":1,"id":7,"name":"Driveway"}]}})
            ],
            "Driveway"
        ),
        Some(json!({"cmd":"PtzCtrl","action":0,"param":{"channel":2,"op":"ToPos","id":7}}))
    );
}
