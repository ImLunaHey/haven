use crate::{domain::*, history::HistoryPoint, storage};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(crate) struct AutomationRunCompletion {
    pub(crate) id: Uuid,
    pub(crate) trigger: String,
    pub(crate) started_at: DateTime<Utc>,
    pub(crate) actions_executed: usize,
    pub(crate) errors: Vec<String>,
    pub(crate) status_override: Option<&'static str>,
}

#[derive(sqlx::FromRow)]
pub(crate) struct StoredDeviceTimelineEvent {
    pub(crate) id: Uuid,
    pub(crate) event_type: String,
    pub(crate) capability_id: Option<Uuid>,
    pub(crate) value: Option<serde_json::Value>,
    pub(crate) source: String,
    pub(crate) created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub(crate) struct Command {
    pub(crate) value: CapabilityValue,
}

#[derive(Deserialize)]
pub(crate) struct ModeCommand {
    pub(crate) mode: HouseholdMode,
    pub(crate) duration_minutes: Option<i64>,
}

#[derive(Deserialize)]
pub(crate) struct AutomationInput {
    pub(crate) name: String,
    pub(crate) enabled: bool,
    pub(crate) trigger: AutomationTrigger,
    #[serde(default)]
    pub(crate) conditions: Vec<AutomationCondition>,
    #[serde(default)]
    pub(crate) actions: Vec<AutomationAction>,
    pub(crate) cooldown_seconds: u64,
    pub(crate) policy: AutomationPolicy,
}

#[derive(Deserialize)]
pub(crate) struct ClaimDeviceInput {
    pub(crate) address: String,
    pub(crate) room_id: Option<Uuid>,
    pub(crate) name: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct UpdateDeviceInput {
    pub(crate) name: String,
    pub(crate) room_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub(crate) struct AreaInput {
    pub(crate) name: String,
}

#[derive(Deserialize)]
pub(crate) struct RoomInput {
    pub(crate) name: String,
    pub(crate) area_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub(crate) struct CalendarEventInput {
    pub(crate) title: String,
    pub(crate) start: DateTime<Utc>,
    pub(crate) end: DateTime<Utc>,
    #[serde(default)]
    pub(crate) all_day: bool,
    pub(crate) location: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct TodoInput {
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) completed: bool,
    pub(crate) due: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub(crate) struct ConversationInput {
    pub(crate) text: String,
}

#[derive(Deserialize)]
pub(crate) struct WeatherQuery {
    pub(crate) hours: Option<usize>,
}

#[derive(Deserialize)]
pub(crate) struct LoginInput {
    pub(crate) username: String,
    pub(crate) password: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BackupBundle {
    pub(crate) format: String,
    pub(crate) version: u32,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) snapshot: storage::PlatformSnapshot,
    #[serde(default)]
    pub(crate) history: Vec<HistoryPoint>,
}

#[derive(Serialize)]
pub(crate) struct BackupSummary {
    pub(crate) restored_at: DateTime<Utc>,
    pub(crate) rooms: usize,
    pub(crate) devices: usize,
    pub(crate) automations: usize,
    pub(crate) scenes: usize,
    pub(crate) history_points: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_rejects_untyped_capability_values() {
        assert!(
            serde_json::from_str::<Command>(r#"{"value":{"unexpected":true}}"#).is_err(),
            "capability values must use a typed variant"
        );
    }
}
