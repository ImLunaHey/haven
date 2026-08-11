use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OnvifRecordingStatus {
    Initiated,
    Recording,
    Stopped,
    Removing,
    Removed,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OnvifRecordingTrackType {
    Video,
    Audio,
    Metadata,
    Extended,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifRecordingTrackInfo {
    pub kind: Option<OnvifRecordingTrackType>,
    pub description: Option<String>,
    pub data_from: Option<DateTime<Utc>>,
    pub data_to: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifRecordingInfo {
    pub id: String,
    pub name: String,
    pub location: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub maximum_retention_time: Option<String>,
    pub earliest_recording: Option<DateTime<Utc>>,
    pub latest_recording: Option<DateTime<Utc>>,
    pub status: Option<OnvifRecordingStatus>,
    pub tracks: Vec<OnvifRecordingTrackInfo>,
}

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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OnvifMediaServiceVersion {
    Media1,
    Media2,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OnvifInfraredMode {
    Auto,
    Day,
    Night,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct OnvifImagingRange {
    pub value: f32,
    pub minimum: f32,
    pub maximum: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct OnvifImagingInfo {
    pub brightness: Option<OnvifImagingRange>,
    pub color_saturation: Option<OnvifImagingRange>,
    pub contrast: Option<OnvifImagingRange>,
    pub sharpness: Option<OnvifImagingRange>,
    pub infrared_mode: Option<OnvifInfraredMode>,
    pub infrared_modes: Vec<OnvifInfraredMode>,
    pub autofocus_enabled: Option<bool>,
    pub autofocus_supported: bool,
    pub wiper_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifCameraCandidate {
    pub id: String,
    pub name: String,
    pub device_service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct OnvifCameraDetails {
    pub camera_id: String,
    pub media_service_version: OnvifMediaServiceVersion,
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
    pub recording_supported: bool,
    pub recording_search_supported: bool,
    pub recording_search_complete: bool,
    pub replay_supported: bool,
    pub recordings: Vec<OnvifRecordingInfo>,
    pub imaging: Option<OnvifImagingInfo>,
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

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(tag = "setting", rename_all = "snake_case")]
pub enum OnvifImagingInput {
    Brightness { value: f32 },
    ColorSaturation { value: f32 },
    Contrast { value: f32 },
    Sharpness { value: f32 },
    InfraredMode { mode: OnvifInfraredMode },
    Autofocus { enabled: bool },
    Wiper { enabled: bool },
}
