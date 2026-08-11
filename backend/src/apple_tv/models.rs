use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvServiceInfo {
    pub protocol: String,
    pub identifier: Option<String>,
    pub port: u16,
    pub pairing: String,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvDevice {
    pub identifier: String,
    pub identifiers: Vec<String>,
    pub name: String,
    pub address: String,
    pub model: String,
    pub model_id: Option<String>,
    pub operating_system: String,
    pub version: Option<String>,
    pub build: Option<String>,
    pub mac: Option<String>,
    pub deep_sleep: bool,
    pub services: Vec<AppleTvServiceInfo>,
    pub required_pairing_protocols: Vec<String>,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvState {
    #[serde(flatten)]
    pub device: AppleTvDevice,
    pub available: bool,
    pub power: Option<String>,
    pub playback: String,
    pub media_type: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub series_name: Option<String>,
    pub position_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    pub app_name: Option<String>,
    pub app_identifier: Option<String>,
    pub volume: Option<f64>,
    pub apps: Vec<AppleTvApp>,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvApp {
    pub name: String,
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AppleTvControllerStatus {
    Disabled,
    Starting,
    Discovering,
    Ready,
    Degraded,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvControllerState {
    pub enabled: bool,
    pub status: AppleTvControllerStatus,
    pub detail: String,
    pub devices: Vec<AppleTvDevice>,
}

impl AppleTvControllerState {
    pub(super) fn disabled() -> Self {
        Self {
            enabled: false,
            status: AppleTvControllerStatus::Disabled,
            detail: "Enable Apple TV to discover local Apple media devices.".into(),
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct AppleTvPairStartInput {
    pub identifier: String,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvPairStartResult {
    pub session_id: String,
    pub protocol: String,
    pub device_provides_pin: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct AppleTvPairFinishInput {
    pub session_id: String,
    pub pin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvPairFinishResult {
    pub paired: bool,
    pub remaining_protocols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvForgetInput {
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum HelperMessage {
    Ready,
    Discovery {
        devices: Vec<AppleTvDevice>,
    },
    State {
        device: Box<AppleTvState>,
    },
    Availability {
        identifier: String,
        available: bool,
        error: Option<String>,
    },
    DeviceError {
        identifier: String,
        error: String,
    },
    ScanError {
        error: String,
    },
    Response {
        request_id: Option<String>,
        ok: bool,
        result: Option<serde_json::Value>,
        error: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_push_state_without_protocol_leaking_into_capabilities() {
        let message: HelperMessage = serde_json::from_str(
            r#"{"type":"state","device":{"identifier":"tv","identifiers":["tv"],"name":"Lounge","address":"10.0.0.37","model":"Apple TV 4K","model_id":"AppleTV14,1","operating_system":"tvos","version":"26.6","build":null,"mac":null,"deep_sleep":false,"services":[],"required_pairing_protocols":[],"paired":true,"available":true,"power":"on","playback":"playing","media_type":"video","title":"Arrival","artist":null,"album":null,"series_name":null,"position_seconds":20,"duration_seconds":120,"app_name":"Jellyfin","app_identifier":"org.jellyfin","volume":25,"apps":[],"features":["play","pause"]}}"#,
        )
        .expect("state");
        let HelperMessage::State { device } = message else {
            panic!("expected state");
        };
        assert_eq!(device.title.as_deref(), Some("Arrival"));
        assert_eq!(device.volume, Some(25.0));
    }
}
