use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DlnaServer {
    pub id: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub search_capabilities: Vec<String>,
    pub sort_capabilities: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DlnaSortOrder {
    #[default]
    Default,
    TitleAscending,
    TitleDescending,
}

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DlnaObjectKind {
    Container,
    Audio,
    Video,
    Image,
    #[default]
    Other,
}

#[derive(Debug, Clone, Serialize, PartialEq, TS)]
#[ts(export)]
pub struct DlnaResource {
    pub url: String,
    pub protocol_info: Option<String>,
    pub mime_type: Option<String>,
    pub duration_seconds: Option<f64>,
    #[ts(type = "number | null")]
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, TS)]
#[ts(export)]
pub struct DlnaObject {
    pub id: String,
    pub parent_id: String,
    pub title: String,
    pub kind: DlnaObjectKind,
    pub child_count: Option<u32>,
    pub album_art_url: Option<String>,
    pub creator: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub resources: Vec<DlnaResource>,
}

#[derive(Debug, Clone, Serialize, PartialEq, TS)]
#[ts(export)]
pub struct DlnaBrowseResult {
    pub server_id: String,
    pub object_id: String,
    pub number_returned: u32,
    pub total_matches: u32,
    pub items: Vec<DlnaObject>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DlnaPlaybackInput {
    pub server_id: String,
    pub renderer_id: Uuid,
    pub object_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, TS)]
#[ts(export)]
pub struct DlnaPlaybackResult {
    pub renderer_id: Uuid,
    pub title: String,
    pub resource_url: String,
    pub mime_type: Option<String>,
    pub protocol_info: String,
}

#[derive(Debug, Clone)]
pub(crate) struct DlnaPlaybackSelection {
    pub title: String,
    pub resource: DlnaResource,
    pub protocol_info: String,
}
