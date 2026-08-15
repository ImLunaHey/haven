use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ReolinkRecordingInfo {
    pub id: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub size_bytes: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub stream: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ReolinkCameraDetails {
    pub camera_id: String,
    pub events_supported: bool,
    pub event_connected: bool,
    pub stream_available: bool,
    pub recording_search_complete: bool,
    pub recordings: Vec<ReolinkRecordingInfo>,
}
