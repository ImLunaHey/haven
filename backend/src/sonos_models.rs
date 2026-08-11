use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosPlayerSummary {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub software_version: Option<String>,
    pub group_id: String,
    pub coordinator: bool,
    pub satellites: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosGroupSummary {
    pub id: String,
    pub name: String,
    pub coordinator_id: String,
    pub member_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosAlarmSummary {
    pub id: u32,
    pub start_time: String,
    pub duration: Option<String>,
    pub recurrence: String,
    pub enabled: bool,
    pub player_id: String,
    pub source_title: String,
    pub favorite_id: Option<String>,
    pub play_mode: String,
    pub volume: u8,
    pub include_linked_zones: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosOverview {
    pub status: String,
    pub event_subscriptions: usize,
    pub groups: Vec<SonosGroupSummary>,
    pub players: Vec<SonosPlayerSummary>,
    pub alarms: Vec<SonosAlarmSummary>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosFavoriteSummary {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub has_artwork: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SonosGroupCommandInput {
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    ClearQueue,
    PlayQueue { index: u32 },
    RemoveQueueItem { index: u32 },
    SetPlayMode { mode: String },
    SetCrossfade { enabled: bool },
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SonosGroupingInput {
    Join { coordinator_id: String },
    Unjoin,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosFavoritePlaybackInput {
    pub group_id: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosQueueAddInput {
    pub uri: String,
    pub title: String,
    pub position: Option<u32>,
    pub as_next: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SonosAlarmSourceInput {
    Chime,
    Favorite { favorite_id: String },
    Existing,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosAlarmInput {
    pub start_time: String,
    pub duration: Option<String>,
    pub recurrence: String,
    pub enabled: bool,
    pub player_id: String,
    pub source: SonosAlarmSourceInput,
    pub play_mode: String,
    pub volume: u8,
    pub include_linked_zones: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosAlarmEnabledInput {
    pub enabled: bool,
}
