use crate::{
    BackupBundle,
    domain::{
        Automation, AutomationAction, AutomationCondition, AutomationTrigger, Capability,
        CapabilityKind, Home, Scene, SceneAction,
    },
    scene_engine::valid_restore_key,
};
use axum::http::StatusCode;
use chrono::NaiveTime;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

type ValidationResult<T = ()> = Result<T, StatusCode>;

struct BackupIndex<'a> {
    room_ids: HashSet<Uuid>,
    device_ids: HashSet<Uuid>,
    capabilities: HashMap<Uuid, (Uuid, &'a Capability)>,
}

pub(crate) fn validate_backup(bundle: &BackupBundle) -> ValidationResult {
    validate_header(bundle)?;
    let index = index_home(&bundle.snapshot.home)?;
    validate_history(bundle, &index)?;
    validate_certifications(bundle, &index)?;
    let scene_ids = validate_scenes(&bundle.snapshot.scenes, &index)?;
    validate_restore_points(bundle, &index)?;
    let automation_ids = validate_automations(&bundle.snapshot.automations, &index, &scene_ids)?;
    if bundle
        .snapshot
        .runs
        .iter()
        .any(|run| !automation_ids.contains(&run.automation_id))
    {
        return invalid();
    }
    Ok(())
}

fn validate_header(bundle: &BackupBundle) -> ValidationResult {
    if bundle.format != "haven-backup"
        || bundle.version != 1
        || bundle.snapshot.home.name.trim().is_empty()
    {
        return invalid();
    }
    Ok(())
}

fn index_home(home: &Home) -> ValidationResult<BackupIndex<'_>> {
    let mut index = BackupIndex {
        room_ids: HashSet::new(),
        device_ids: HashSet::new(),
        capabilities: HashMap::new(),
    };
    for room in &home.rooms {
        if !index.room_ids.insert(room.id) || room.name.trim().is_empty() {
            return invalid();
        }
        for device in &room.devices {
            index_device(&mut index, device, Some(room.id))?;
        }
    }
    for service in &home.services {
        index_device(&mut index, service, None)?;
    }
    Ok(index)
}

fn index_device<'a>(
    index: &mut BackupIndex<'a>,
    device: &'a crate::domain::Device,
    room_id: Option<Uuid>,
) -> ValidationResult {
    if device.room_id != room_id
        || !index.device_ids.insert(device.id)
        || device.name.trim().is_empty()
    {
        return invalid();
    }
    for capability in &device.capabilities {
        if index
            .capabilities
            .insert(capability.id, (device.id, capability))
            .is_some()
            || !capability.accepts(&capability.value)
        {
            return invalid();
        }
    }
    Ok(())
}

fn validate_history(bundle: &BackupBundle, index: &BackupIndex<'_>) -> ValidationResult {
    if bundle.history.iter().any(|point| {
        !point.value.is_finite() || !index.capabilities.contains_key(&point.capability_id)
    }) {
        return invalid();
    }
    Ok(())
}

fn validate_certifications(bundle: &BackupBundle, index: &BackupIndex<'_>) -> ValidationResult {
    let mut ids = HashSet::new();
    if bundle.snapshot.certifications.iter().any(|certification| {
        !ids.insert(certification.id)
            || !index.device_ids.contains(&certification.device_id)
            || certification.checks.is_empty()
    }) {
        return invalid();
    }
    Ok(())
}

fn validate_scenes(scenes: &[Scene], index: &BackupIndex<'_>) -> ValidationResult<HashSet<Uuid>> {
    let mut ids = HashSet::new();
    for scene in scenes {
        if !ids.insert(scene.id) || scene.name.trim().is_empty() {
            return invalid();
        }
        validate_scene_actions(&scene.actions, index)?;
    }
    Ok(ids)
}

fn validate_restore_points(bundle: &BackupBundle, index: &BackupIndex<'_>) -> ValidationResult {
    for (key, actions) in &bundle.snapshot.scene_restore_points {
        if !valid_restore_key(key) {
            return invalid();
        }
        validate_scene_actions(actions, index)?;
    }
    Ok(())
}

fn validate_scene_actions(actions: &[SceneAction], index: &BackupIndex<'_>) -> ValidationResult {
    for action in actions {
        let Some((device_id, capability)) = index.capabilities.get(&action.capability_id) else {
            return invalid();
        };
        if *device_id != action.device_id
            || !capability.writable
            || !capability.accepts(&action.value)
        {
            return invalid();
        }
    }
    Ok(())
}

fn validate_automations(
    automations: &[Automation],
    index: &BackupIndex<'_>,
    scene_ids: &HashSet<Uuid>,
) -> ValidationResult<HashSet<Uuid>> {
    let mut ids = HashSet::new();
    for automation in automations {
        if !ids.insert(automation.id)
            || automation.name.trim().is_empty()
            || !valid_trigger(&automation.trigger, index)
        {
            return invalid();
        }
        validate_conditions(&automation.conditions, index)?;
        validate_actions(&automation.actions, index, scene_ids)?;
    }
    Ok(ids)
}

fn valid_trigger(trigger: &AutomationTrigger, index: &BackupIndex<'_>) -> bool {
    match trigger {
        AutomationTrigger::CapabilityChanged { capability_id } => {
            index.capabilities.contains_key(capability_id)
        }
        AutomationTrigger::NumericAbove {
            capability_id,
            value,
        }
        | AutomationTrigger::NumericBelow {
            capability_id,
            value,
        } => value.is_finite() && numeric_capability(index, capability_id),
        AutomationTrigger::BooleanBecameTrue { capability_id }
        | AutomationTrigger::BooleanBecameFalse { capability_id } => index
            .capabilities
            .get(capability_id)
            .is_some_and(|(_, capability)| capability.value.boolean().is_some()),
        AutomationTrigger::EventReceived {
            capability_id,
            value,
        } => index
            .capabilities
            .get(capability_id)
            .is_some_and(|(_, capability)| {
                matches!(
                    capability.kind,
                    CapabilityKind::ButtonEvent | CapabilityKind::DimmerEvent
                ) && value.as_ref().is_none_or(|value| !value.trim().is_empty())
            }),
        AutomationTrigger::Time { time, .. } => NaiveTime::parse_from_str(time, "%H:%M").is_ok(),
        AutomationTrigger::HouseholdModeChanged { .. } | AutomationTrigger::Manual => true,
        AutomationTrigger::CameraEvent {
            camera_id,
            kind,
            detection,
        } => {
            camera_id
                .as_ref()
                .is_none_or(|camera_id| !camera_id.trim().is_empty())
                && (kind.is_some() || detection.is_some())
        }
        AutomationTrigger::MediaPlayback { device_name, .. } => device_name
            .as_ref()
            .is_none_or(|device_name| !device_name.trim().is_empty()),
    }
}

fn validate_conditions(
    conditions: &[AutomationCondition],
    index: &BackupIndex<'_>,
) -> ValidationResult {
    for condition in conditions {
        let valid = match condition {
            AutomationCondition::Comparison {
                capability_id,
                value,
                ..
            } => index
                .capabilities
                .get(capability_id)
                .is_some_and(|(_, capability)| capability.accepts(value)),
            AutomationCondition::CapabilityComparison {
                left_capability_id,
                right_capability_id,
                margin,
                ..
            } => {
                margin.is_finite()
                    && *margin >= 0.0
                    && numeric_capability(index, left_capability_id)
                    && numeric_capability(index, right_capability_id)
            }
            AutomationCondition::RoomOccupancy { room_id, .. } => index.room_ids.contains(room_id),
            AutomationCondition::TimeRange { start, end } => {
                NaiveTime::parse_from_str(start, "%H:%M").is_ok()
                    && NaiveTime::parse_from_str(end, "%H:%M").is_ok()
            }
            AutomationCondition::SunBelowHorizon { offset_minutes } => {
                (-180..=180).contains(offset_minutes)
            }
            _ => true,
        };
        if !valid {
            return invalid();
        }
    }
    Ok(())
}

fn validate_actions(
    actions: &[AutomationAction],
    index: &BackupIndex<'_>,
    scene_ids: &HashSet<Uuid>,
) -> ValidationResult {
    for action in actions {
        let valid = match action {
            AutomationAction::SetCapability {
                device_id,
                capability_id,
                value,
            } => index.capabilities.get(capability_id).is_some_and(
                |(expected_device, capability)| {
                    expected_device == device_id && capability.writable && capability.accepts(value)
                },
            ),
            AutomationAction::ActivateScene { scene_id } => scene_ids.contains(scene_id),
            AutomationAction::ActivateSceneWithRestore {
                scene_id,
                restore_key,
            } => scene_ids.contains(scene_id) && valid_restore_key(restore_key),
            AutomationAction::RestoreScene { restore_key } => valid_restore_key(restore_key),
            AutomationAction::ControlMedia { device_name, .. } => device_name
                .as_ref()
                .is_none_or(|name| !name.trim().is_empty()),
            AutomationAction::CreateNotification { title, message, .. } => {
                title
                    .as_ref()
                    .is_none_or(|title| !title.trim().is_empty() && title.chars().count() <= 80)
                    && !message.trim().is_empty()
                    && message.chars().count() <= 4_000
            }
            AutomationAction::LogEvent { message } => !message.trim().is_empty(),
            _ => true,
        };
        if !valid {
            return invalid();
        }
    }
    Ok(())
}

fn numeric_capability(index: &BackupIndex<'_>, id: &Uuid) -> bool {
    index
        .capabilities
        .get(id)
        .is_some_and(|(_, capability)| capability.value.number().is_some())
}

fn invalid<T>() -> ValidationResult<T> {
    Err(StatusCode::UNPROCESSABLE_ENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api_models::BackupBundle, seed, storage};
    use chrono::Utc;
    use std::collections::{HashMap, VecDeque};

    fn valid_bundle() -> BackupBundle {
        let (home, scenes, automations) = seed::seed();
        BackupBundle {
            format: "haven-backup".into(),
            version: 1,
            created_at: Utc::now(),
            snapshot: storage::PlatformSnapshot {
                home,
                scenes,
                automations,
                runs: VecDeque::new(),
                notifications: VecDeque::new(),
                activity: VecDeque::new(),
                context: None,
                calendar: vec![],
                todos: vec![],
                scene_restore_points: HashMap::new(),
                certifications: VecDeque::new(),
                pending_automations: VecDeque::new(),
                energy_tariff: Default::default(),
            },
            history: vec![],
        }
    }

    #[test]
    fn backup_validation_rejects_dangling_scene_actions() {
        let mut bundle = valid_bundle();
        bundle.snapshot.scenes[0].actions[0].device_id = Uuid::new_v4();

        assert_eq!(validate_backup(&bundle), invalid());
    }

    #[test]
    fn backup_validation_accepts_a_complete_seed_snapshot() {
        assert_eq!(validate_backup(&valid_bundle()), Ok(()));
    }
}
