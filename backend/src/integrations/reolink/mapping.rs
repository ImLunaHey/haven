mod controls;

use controls::add_ptz_observation;
pub use controls::command;
pub(in crate::integrations::reolink) use controls::ptz_command;

use serde_json::Value;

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
    pub partial_failure: bool,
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
    pub refresh_succeeded: bool,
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
                refresh_succeeded: !state.is_empty() || !descriptor.online,
            }
        })
        .collect();
    Ok(HostSnapshot {
        name: host_name,
        model: host_model,
        firmware: host_firmware,
        channels,
        partial_failure: false,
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

pub(super) fn command_value<'a>(responses: &'a [Value], command: &str) -> Option<&'a Value> {
    responses
        .iter()
        .find(|item| {
            item.get("cmd").and_then(Value::as_str) == Some(command)
                && item.get("code").and_then(Value::as_i64).unwrap_or(1) == 0
        })
        .and_then(|item| item.get("value"))
}

pub(super) fn text(value: Option<&Value>) -> Option<String> {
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
mod tests;
