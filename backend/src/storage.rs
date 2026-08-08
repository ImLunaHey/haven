use crate::domain::{
    ActivityEntry, Automation, AutomationRun, CalendarEvent, Home, HouseholdContext, Notification,
    Scene, TodoItem,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::VecDeque;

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
}

pub async fn load(pool: &PgPool) -> Result<Option<PlatformSnapshot>, sqlx::Error> {
    let document = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT document FROM platform_snapshots WHERE snapshot_key = 'primary'",
    )
    .fetch_optional(pool)
    .await?;
    document
        .map(|mut document| {
            migrate_legacy_automations(&mut document);
            serde_json::from_value(document)
        })
        .transpose()
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

fn migrate_legacy_automations(document: &mut serde_json::Value) {
    let Some(automations) = document
        .get_mut("automations")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    for automation in automations {
        let Some(object) = automation.as_object_mut() else {
            continue;
        };
        if object.contains_key("trigger") {
            continue;
        }
        let Some(capability_id) = object.remove("trigger_capability_id") else {
            continue;
        };
        let trigger = if let Some(value) = object.remove("above").filter(|value| !value.is_null()) {
            serde_json::json!({"type":"numeric_above","capability_id":capability_id,"value":value})
        } else if let Some(value) = object.remove("below").filter(|value| !value.is_null()) {
            serde_json::json!({"type":"numeric_below","capability_id":capability_id,"value":value})
        } else {
            serde_json::json!({"type":"capability_changed","capability_id":capability_id})
        };
        object.insert("trigger".into(), trigger);
        object.insert("cooldown_seconds".into(), serde_json::json!(300));

        if let Some(conditions) = object
            .get_mut("conditions")
            .and_then(serde_json::Value::as_array_mut)
        {
            for condition in conditions {
                if let Some(condition) = condition.as_object_mut() {
                    condition.insert("type".into(), serde_json::json!("comparison"));
                }
            }
        }
        let legacy_action = object.remove("action");
        let mut actions = object
            .remove("actions")
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default();
        if actions.is_empty()
            && let Some(action) = legacy_action
        {
            actions.push(action);
        }
        for action in &mut actions {
            if let Some(action) = action.as_object_mut() {
                action.insert("type".into(), serde_json::json!("set_capability"));
            }
        }
        object.insert("actions".into(), serde_json::Value::Array(actions));
    }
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

    #[test]
    fn migrates_threshold_automations_without_losing_actions() {
        let id = uuid::Uuid::new_v4();
        let mut document = serde_json::json!({
            "automations": [{
                "trigger_capability_id": id,
                "above": 70.0,
                "below": null,
                "action": {"device_id": id, "capability_id": id, "value": true},
                "conditions": [],
                "actions": []
            }]
        });
        migrate_legacy_automations(&mut document);
        let automation = &document["automations"][0];
        assert_eq!(automation["trigger"]["type"], "numeric_above");
        assert_eq!(automation["actions"][0]["type"], "set_capability");
        assert!(automation.get("action").is_none());
    }
}
