use crate::domain::{
    ActivityEntry, Automation, AutomationRun, CalendarEvent, DeviceCertification,
    EnergyTariffSettings, Home, HouseholdContext, Notification, Scene, SceneAction, TodoItem,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::{HashMap, VecDeque};

pub async fn last_saved_at(
    pool: &PgPool,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, sqlx::Error> {
    sqlx::query_scalar("SELECT updated_at FROM platform_snapshots WHERE snapshot_key = 'primary'")
        .fetch_optional(pool)
        .await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSnapshot {
    pub home: Home,
    pub scenes: Vec<Scene>,
    pub automations: Vec<Automation>,
    #[serde(default)]
    pub runs: VecDeque<AutomationRun>,
    #[serde(default)]
    pub notifications: VecDeque<Notification>,
    #[serde(default)]
    pub activity: VecDeque<ActivityEntry>,
    #[serde(default)]
    pub context: Option<HouseholdContext>,
    #[serde(default)]
    pub calendar: Vec<CalendarEvent>,
    #[serde(default)]
    pub todos: Vec<TodoItem>,
    #[serde(default)]
    pub scene_restore_points: HashMap<String, Vec<SceneAction>>,
    #[serde(default)]
    pub certifications: VecDeque<DeviceCertification>,
    pub pending_automations: VecDeque<PendingAutomationExecution>,
    #[serde(default)]
    pub energy_tariff: EnergyTariffSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingAutomationExecution {
    pub id: uuid::Uuid,
    pub automation: Automation,
    pub trigger: String,
    pub reason: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub next_action_index: usize,
    pub resume_at: Option<chrono::DateTime<chrono::Utc>>,
    pub actions_executed: usize,
    pub errors: Vec<String>,
}

pub async fn load(pool: &PgPool) -> Result<Option<PlatformSnapshot>, sqlx::Error> {
    let document = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT document FROM platform_snapshots WHERE snapshot_key = 'primary'",
    )
    .fetch_optional(pool)
    .await?;
    document
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

pub async fn save(pool: &PgPool, snapshot: &PlatformSnapshot) -> Result<(), sqlx::Error> {
    let document =
        serde_json::to_value(snapshot).map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
    sqlx::query(
        "INSERT INTO platform_snapshots (snapshot_key, document, updated_at) VALUES ('primary', $1, now()) ON CONFLICT (snapshot_key) DO UPDATE SET document = EXCLUDED.document, updated_at = EXCLUDED.updated_at",
    )
    .bind(document)
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn platform_snapshot_round_trips_scene_restore_points() {
        let (home, scenes, automations) = crate::seed::seed();
        let action = scenes[0].actions[0].clone();
        let pending = PendingAutomationExecution {
            id: uuid::Uuid::new_v4(),
            automation: automations[0].clone(),
            trigger: "state_transition".into(),
            reason: "Humidity stayed high.".into(),
            started_at: chrono::Utc::now(),
            next_action_index: 1,
            resume_at: Some(chrono::Utc::now() + chrono::Duration::minutes(2)),
            actions_executed: 1,
            errors: Vec::new(),
        };
        let snapshot = PlatformSnapshot {
            home,
            scenes,
            automations,
            runs: VecDeque::new(),
            notifications: VecDeque::new(),
            activity: VecDeque::new(),
            context: None,
            calendar: Vec::new(),
            todos: Vec::new(),
            scene_restore_points: HashMap::from([("media_lounge".into(), vec![action.clone()])]),
            certifications: VecDeque::new(),
            pending_automations: VecDeque::from([pending.clone()]),
            energy_tariff: EnergyTariffSettings::default(),
        };
        let document = serde_json::to_value(&snapshot).expect("snapshot serializes");
        let restored: PlatformSnapshot =
            serde_json::from_value(document).expect("snapshot deserializes");
        let restored_action = &restored.scene_restore_points["media_lounge"][0];
        assert_eq!(restored_action.device_id, action.device_id);
        assert_eq!(restored_action.capability_id, action.capability_id);
        assert_eq!(restored_action.value, action.value);
        let restored_pending = &restored.pending_automations[0];
        assert_eq!(restored_pending.id, pending.id);
        assert_eq!(restored_pending.next_action_index, 1);
        assert_eq!(restored_pending.automation.policy.for_seconds, 180);
    }
}
