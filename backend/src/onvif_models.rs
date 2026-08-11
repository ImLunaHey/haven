use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifMediaProfileInfo {
    pub token: String,
    pub name: String,
    pub encoding: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub frame_rate: Option<u16>,
    pub has_microphone: bool,
    pub has_speaker: bool,
    pub has_ptz: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifPtzPresetInfo {
    pub token: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifCameraCandidate {
    pub id: String,
    pub name: String,
    pub device_service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifCameraDetails {
    pub camera_id: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware_version: Option<String>,
    pub serial_number: Option<String>,
    pub hardware_id: Option<String>,
    pub events_supported: bool,
    pub event_connected: bool,
    pub ptz_supported: bool,
    pub snapshot_available: bool,
    pub stream_available: bool,
    pub profiles: Vec<OnvifMediaProfileInfo>,
    pub presets: Vec<OnvifPtzPresetInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum OnvifPtzInput {
    Continuous {
        pan: Option<f32>,
        tilt: Option<f32>,
        zoom: Option<f32>,
        duration_ms: u32,
    },
    Relative {
        pan: Option<f32>,
        tilt: Option<f32>,
        zoom: Option<f32>,
        speed: Option<f32>,
    },
    Absolute {
        pan: Option<f32>,
        tilt: Option<f32>,
        zoom: Option<f32>,
        speed: Option<f32>,
    },
    GotoPreset {
        token: String,
    },
    Stop {
        pan_tilt: bool,
        zoom: bool,
    },
}
