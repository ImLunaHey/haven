use serde_json::{Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::ReolinkError;

#[derive(Debug, Clone)]
pub struct HostSnapshot {
    pub name: String,
    pub model: String,
    pub firmware: Option<String>,
    pub channels: Vec<ChannelSnapshot>,
}

#[derive(Debug, Clone)]
pub struct ChannelSnapshot {
    pub channel: u8,
    pub uid: Option<String>,
    pub name: String,
    pub model: String,
    pub online: bool,
    pub firmware: Option<String>,
    pub observations: Vec<ObservedCapability>,
    pub has_smart_detect: bool,
    pub has_speaker: bool,
    pub recording: bool,
    pub motion: bool,
    pub visitor: bool,
    pub detections: Vec<String>,
    pub stream_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelTarget {
    pub host_id: String,
    pub channel: u8,
    pub stream_url: Option<String>,
}

pub(super) struct ChannelDescriptor {
    pub channel: u8,
    pub uid: Option<String>,
    pub name: Option<String>,
    pub model: Option<String>,
    pub online: bool,
}

pub fn camera_address(host_id: &str, channel: u8, uid: Option<&str>) -> String {
    let identity = uid
        .filter(|value| safe_identity(value))
        .map(|value| format!("uid-{value}"))
        .unwrap_or_else(|| channel.to_string());
    format!("reolink:{host_id}:{identity}")
}

pub fn observations(snapshot: &ChannelSnapshot) -> Vec<ObservedCapability> {
    snapshot.observations.clone()
}

pub(super) fn channel_descriptors(host: &[Value]) -> Vec<ChannelDescriptor> {
    if let Some(status) = command_value(host, "GetChannelstatus")
        .and_then(|value| value.get("status"))
        .and_then(Value::as_array)
    {
        return status
            .iter()
            .filter_map(|item| {
                Some(ChannelDescriptor {
                    channel: u8::try_from(item.get("channel")?.as_u64()?).ok()?,
                    uid: text(item.get("uid")),
                    name: text(item.get("name")),
                    model: text(item.get("typeInfo")),
                    online: item
                        .get("online")
                        .and_then(Value::as_i64)
                        .unwrap_or_default()
                        == 1,
                })
            })
            .collect();
    }
    let count = command_value(host, "GetDevInfo")
        .and_then(|value| value.pointer("/DevInfo/channelNum"))
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .min(64);
    (0..count)
        .filter_map(|channel| u8::try_from(channel).ok())
        .map(|channel| ChannelDescriptor {
            channel,
            uid: None,
            name: None,
            model: None,
            online: true,
        })
        .collect()
}

pub(super) fn snapshot(
    configured_name: &str,
    host: &[Value],
    states: &[(u8, Vec<Value>)],
) -> Result<HostSnapshot, ReolinkError> {
    let info = command_value(host, "GetDevInfo")
        .and_then(|value| value.get("DevInfo"))
        .ok_or_else(|| ReolinkError::InvalidResponse("missing device information".into()))?;
    let host_name = text(info.get("name")).unwrap_or_else(|| configured_name.into());
    let host_model = text(info.get("model")).unwrap_or_else(|| "Reolink camera".into());
    let host_firmware = text(info.get("firmVer"));
    let descriptors = channel_descriptors(host);
    let multiple_channels = descriptors.len() > 1;
    let channels = descriptors
        .into_iter()
        .map(|descriptor| {
            let state = states
                .iter()
                .find(|(channel, _)| *channel == descriptor.channel)
                .map(|(_, value)| value.as_slice())
                .unwrap_or(&[]);
            let mut observations = vec![
                boolean(
                    "Connectivity",
                    CapabilityKind::Connectivity,
                    descriptor.online,
                    false,
                ),
                text_observation("Snapshot", CapabilityKind::CameraStream, "snapshot", false),
            ];
            if let Some(value) = command_value(state, "GetMdState")
                .and_then(|value| value.get("state"))
                .and_then(Value::as_i64)
            {
                observations.push(boolean("Motion", CapabilityKind::Motion, value == 1, false));
            }
            let has_smart_detect = add_ai_observations(state, &mut observations);
            let (motion, visitor, detections) = add_event_observations(state, &mut observations);
            add_battery_observations(state, &mut observations);
            add_floodlight_observations(state, &mut observations);
            let has_speaker = command_value(state, "GetAudioAlarmV20").is_some();
            if has_speaker {
                observations.push(boolean("Siren", CapabilityKind::Siren, false, true));
            }
            add_ptz_observation(state, &mut observations);
            ChannelSnapshot {
                channel: descriptor.channel,
                uid: descriptor.uid,
                name: descriptor.name.unwrap_or_else(|| {
                    if multiple_channels {
                        format!("{host_name} channel {}", descriptor.channel + 1)
                    } else {
                        host_name.clone()
                    }
                }),
                model: descriptor.model.unwrap_or_else(|| host_model.clone()),
                online: descriptor.online,
                firmware: host_firmware.clone(),
                observations,
                has_smart_detect,
                has_speaker,
                recording: recording_enabled(state),
                motion,
                visitor,
                detections,
                stream_url: rtsp_url(state),
            }
        })
        .collect();
    Ok(HostSnapshot {
        name: host_name,
        model: host_model,
        firmware: host_firmware,
        channels,
    })
}

fn rtsp_url(state: &[Value]) -> Option<String> {
    let value = command_value(state, "GetRtspUrl")?.get("rtspUrl")?;
    text(value.get("mainStream")).or_else(|| text(value.get("subStream")))
}

fn add_event_observations(
    state: &[Value],
    observations: &mut Vec<ObservedCapability>,
) -> (bool, bool, Vec<String>) {
    let events = command_value(state, "GetEvents");
    let motion = events
        .and_then(|value| value.get("md"))
        .filter(|value| value.get("support").and_then(Value::as_i64).unwrap_or(1) == 1)
        .and_then(|value| value.get("alarm_state"))
        .and_then(Value::as_i64)
        .map(|value| value == 1)
        .or_else(|| {
            command_value(state, "GetMdState")
                .and_then(|value| value.get("state"))
                .and_then(Value::as_i64)
                .map(|value| value == 1)
        })
        .unwrap_or(false);
    let visitor = events
        .and_then(|value| value.get("visitor"))
        .filter(|value| value.get("support").and_then(Value::as_i64) == Some(1))
        .and_then(|value| value.get("alarm_state"))
        .and_then(Value::as_i64)
        == Some(1);
    let detections = events
        .and_then(|value| value.get("ai"))
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, value)| {
            value.get("support").and_then(Value::as_i64) == Some(1)
                && value.get("alarm_state").and_then(Value::as_i64) == Some(1)
        })
        .map(|(name, _)| name.clone())
        .collect::<Vec<_>>();
    if visitor {
        observations.push(text_observation(
            "Doorbell",
            CapabilityKind::ButtonEvent,
            "pressed",
            false,
        ));
    }
    (motion, visitor, detections)
}

fn recording_enabled(state: &[Value]) -> bool {
    ["GetRecV20", "GetRec"].iter().any(|command| {
        command_value(state, command)
            .and_then(|value| value.get("Rec"))
            .is_some_and(|value| {
                value
                    .get("scheduleEnable")
                    .or_else(|| value.get("enable"))
                    .and_then(Value::as_i64)
                    == Some(1)
            })
    })
}

fn add_ai_observations(state: &[Value], observations: &mut Vec<ObservedCapability>) -> bool {
    let Some(ai) = command_value(state, "GetAiState") else {
        return false;
    };
    let mut supported_any = false;
    for (key, value) in ai.as_object().into_iter().flatten() {
        if key == "channel" {
            continue;
        }
        let supported =
            value.as_i64().is_some() || value.get("support").and_then(Value::as_i64) == Some(1);
        if supported {
            supported_any = true;
            let active = value.as_i64() == Some(1)
                || value.get("alarm_state").and_then(Value::as_i64) == Some(1);
            observations.push(boolean(
                &format!("{} detected", readable(key)),
                CapabilityKind::Presence,
                active,
                false,
            ));
        }
    }
    supported_any
}

fn add_battery_observations(state: &[Value], observations: &mut Vec<ObservedCapability>) {
    let Some(battery) =
        command_value(state, "GetBatteryInfo").and_then(|value| value.get("Battery"))
    else {
        return;
    };
    if let Some(level) = battery
        .get("batteryPercent")
        .or_else(|| battery.get("percent"))
        .and_then(Value::as_f64)
    {
        observations.push(number(
            "Battery",
            CapabilityKind::Battery,
            level,
            Some("%"),
            false,
        ));
    }
    if let Some(charging) = battery.get("chargeStatus").and_then(Value::as_i64) {
        observations.push(boolean(
            "Battery charging",
            CapabilityKind::BatteryCharging,
            charging > 0,
            false,
        ));
    }
}

fn add_floodlight_observations(state: &[Value], observations: &mut Vec<ObservedCapability>) {
    let Some(light) = command_value(state, "GetWhiteLed").and_then(|value| value.get("WhiteLed"))
    else {
        return;
    };
    if let Some(on) = light.get("state").and_then(Value::as_i64) {
        observations.push(boolean("Floodlight", CapabilityKind::Switch, on == 1, true));
    }
    if let Some(brightness) = light.get("bright").and_then(Value::as_f64) {
        observations.push(number(
            "Floodlight brightness",
            CapabilityKind::Brightness,
            brightness,
            Some("%"),
            true,
        ));
    }
}

fn add_ptz_observation(state: &[Value], observations: &mut Vec<ObservedCapability>) {
    let Some(presets) = command_value(state, "GetPtzPreset")
        .and_then(|value| value.get("PtzPreset"))
        .and_then(Value::as_array)
    else {
        return;
    };
    let options = presets
        .iter()
        .filter(|preset| preset.get("enable").and_then(Value::as_i64) == Some(1))
        .filter_map(|preset| text(preset.get("name")))
        .collect::<Vec<_>>();
    if !options.is_empty() {
        observations.push(ObservedCapability {
            name: Some("PTZ preset".into()),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text("idle".into()),
            unit: None,
            writable: true,
            options,
        });
    }
}

pub fn command(
    channel: u8,
    kind: &CapabilityKind,
    name: &str,
    value: &CapabilityValue,
    presets: &[String],
) -> Option<Value> {
    match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(on))
            if name.eq_ignore_ascii_case("Floodlight") =>
        {
            Some(
                json!({"cmd":"SetWhiteLed","param":{"WhiteLed":{"channel":channel,"state":u8::from(*on)}}}),
            )
        }
        (CapabilityKind::Brightness, CapabilityValue::Number(level))
            if name.eq_ignore_ascii_case("Floodlight brightness") =>
        {
            Some(
                json!({"cmd":"SetWhiteLed","param":{"WhiteLed":{"channel":channel,"bright":level.clamp(0.0,100.0).round() as u8}}}),
            )
        }
        (CapabilityKind::Siren, CapabilityValue::Boolean(on)) => Some(
            json!({"cmd":"SetAudioAlarmV20","param":{"Audio":{"enable":u8::from(*on),"schedule":{"channel":channel}}}}),
        ),
        (CapabilityKind::ButtonEvent, CapabilityValue::Text(_)) => {
            let _ = presets;
            None
        }
        _ => None,
    }
}

pub(super) fn ptz_command(channel: u8, response: &[Value], requested: &str) -> Option<Value> {
    let preset = command_value(response, "GetPtzPreset")
        .and_then(|value| value.get("PtzPreset"))
        .and_then(Value::as_array)?
        .iter()
        .find(|preset| {
            preset.get("enable").and_then(Value::as_i64) == Some(1)
                && text(preset.get("name")).as_deref() == Some(requested)
        })?;
    let id = preset.get("id").and_then(Value::as_u64)?;
    Some(json!({"cmd":"PtzCtrl","action":0,"param":{"channel":channel,"op":"ToPos","id":id}}))
}

fn command_value<'a>(responses: &'a [Value], command: &str) -> Option<&'a Value> {
    responses
        .iter()
        .find(|item| {
            item.get("cmd").and_then(Value::as_str) == Some(command)
                && item.get("code").and_then(Value::as_i64).unwrap_or(1) == 0
        })
        .and_then(|item| item.get("value"))
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 160)
        .map(str::to_owned)
}

fn readable(value: &str) -> String {
    value.replace('_', " ").replace("people", "person")
}

fn safe_identity(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}

fn number(
    name: &str,
    kind: CapabilityKind,
    value: f64,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    }
}

fn text_observation(
    name: &str,
    kind: CapabilityKind,
    value: &str,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                &[],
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
}
