use crate::{activity_runtime::record_activity, *};

pub(crate) async fn activate_scene(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    execute_scene(&s, id, "A household scene was requested.").await?;
    Ok(StatusCode::ACCEPTED)
}
pub(crate) async fn execute_scene(s: &AppState, id: Uuid, reason: &str) -> Result<(), StatusCode> {
    let scene = s
        .scenes
        .read()
        .await
        .iter()
        .find(|v| v.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    for a in &scene.actions {
        dispatch_capability_command(s, a.device_id, a.capability_id, a.value.clone(), "scene")
            .await?;
    }
    let _ = s.tx.send(RealtimeEvent::SceneActivated {
        scene_id: id,
        name: scene.name.clone(),
    });
    record_activity(
        s,
        "scene",
        format!("{} scene activated", scene.name),
        reason.into(),
        format!("Haven applied {} coordinated actions.", scene.actions.len()),
    )
    .await;
    Ok(())
}

pub(crate) fn valid_restore_key(key: &str) -> bool {
    let trimmed = key.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 64
        && trimmed
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(crate) async fn execute_scene_with_restore(
    s: &AppState,
    scene_id: Uuid,
    restore_key: &str,
) -> Result<(), StatusCode> {
    let scene = s
        .scenes
        .read()
        .await
        .iter()
        .find(|scene| scene.id == scene_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !s
        .scene_restore_points
        .read()
        .await
        .contains_key(restore_key)
    {
        let home = s.home.read().await;
        let restore = scene_restore_actions(&home, &scene);
        drop(home);
        s.scene_restore_points
            .write()
            .await
            .entry(restore_key.into())
            .or_insert(restore);
    }
    execute_scene(
        s,
        scene_id,
        "An automation activated this scene and remembered the previous state.",
    )
    .await
}

fn scene_restore_actions(home: &Home, scene: &Scene) -> Vec<SceneAction> {
    scene
        .actions
        .iter()
        .filter_map(|action| {
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find(|device| device.id == action.device_id)
                .and_then(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| capability.id == action.capability_id)
                        .map(|capability| SceneAction {
                            device_id: action.device_id,
                            capability_id: action.capability_id,
                            value: capability.value.clone(),
                        })
                })
        })
        .collect()
}

pub(crate) async fn restore_scene_point(s: &AppState, restore_key: &str) -> Result<(), StatusCode> {
    let Some(actions) = s.scene_restore_points.write().await.remove(restore_key) else {
        return Ok(());
    };
    for action in &actions {
        dispatch_capability_command(
            s,
            action.device_id,
            action.capability_id,
            action.value.clone(),
            "scene_restore",
        )
        .await?;
    }
    record_activity(
        s,
        "scene",
        "Previous room state restored".into(),
        "A context-aware automation finished.".into(),
        format!("Haven restored {} remembered values.", actions.len()),
    )
    .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_restore_points_capture_previous_values_instead_of_scene_targets() {
        let (home, scenes, _) = seed::seed();
        let scene = scenes
            .iter()
            .find(|scene| scene.name == "Movie Night")
            .expect("seeded movie scene");
        let restore = scene_restore_actions(&home, scene);
        assert_eq!(restore.len(), scene.actions.len());
        for action in &restore {
            let current = home
                .rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find(|device| device.id == action.device_id)
                .and_then(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| capability.id == action.capability_id)
                })
                .expect("scene capability exists");
            assert_eq!(action.value, current.value);
        }
        assert!(valid_restore_key("media_lounge"));
        assert!(!valid_restore_key("media lounge"));
    }
}
