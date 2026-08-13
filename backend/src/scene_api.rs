use crate::*;

pub(crate) async fn scenes(State(s): State<AppState>) -> Json<Vec<Scene>> {
    Json(s.scenes.read().await.clone())
}
pub(crate) async fn create_scene(
    State(s): State<AppState>,
    Json(input): Json<SceneInput>,
) -> Result<(StatusCode, Json<Scene>), StatusCode> {
    validate_scene_input(&s, &input).await?;
    let scene = Scene {
        id: Uuid::new_v4(),
        name: input.name,
        icon: input.icon,
        actions: input.actions,
    };
    s.scenes.write().await.push(scene.clone());
    let _ = s.tx.send(RealtimeEvent::ScenesChanged);
    Ok((StatusCode::CREATED, Json(scene)))
}
pub(crate) async fn update_scene(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SceneInput>,
) -> Result<Json<Scene>, StatusCode> {
    validate_scene_input(&s, &input).await?;
    let scene = Scene {
        id,
        name: input.name,
        icon: input.icon,
        actions: input.actions,
    };
    let mut scenes = s.scenes.write().await;
    let current = scenes
        .iter_mut()
        .find(|scene| scene.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    *current = scene.clone();
    drop(scenes);
    let _ = s.tx.send(RealtimeEvent::ScenesChanged);
    Ok(Json(scene))
}
pub(crate) async fn delete_scene(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    if s.automations.read().await.iter().any(|automation| {
        automation.actions.iter().any(|action| {
            matches!(action,
                AutomationAction::ActivateScene { scene_id }
                | AutomationAction::ActivateSceneWithRestore { scene_id, .. }
                if *scene_id == id
            )
        })
    }) {
        return Err(StatusCode::CONFLICT);
    }
    let mut scenes = s.scenes.write().await;
    let before = scenes.len();
    scenes.retain(|scene| scene.id != id);
    if scenes.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(scenes);
    let _ = s.tx.send(RealtimeEvent::ScenesChanged);
    Ok(StatusCode::NO_CONTENT)
}

async fn validate_scene_input(s: &AppState, input: &SceneInput) -> Result<(), StatusCode> {
    if input.name.trim().is_empty()
        || input.icon.trim().is_empty()
        || input.actions.is_empty()
        || input.actions.len() > 128
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let home = s.home.read().await;
    let valid = input.actions.iter().all(|action| {
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == action.device_id)
            .and_then(|device| {
                if !device.metadata.control_policy().allows_automatic_control() {
                    return None;
                }
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == action.capability_id)
            })
            .is_some_and(|capability| capability.writable && capability.accepts(&action.value))
    });
    if valid {
        Ok(())
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}
