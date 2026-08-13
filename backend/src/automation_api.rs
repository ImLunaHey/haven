use crate::*;

pub(crate) async fn automations(State(s): State<AppState>) -> Json<Vec<Automation>> {
    Json(s.automations.read().await.clone())
}
pub(crate) async fn create_automation(
    State(s): State<AppState>,
    Json(input): Json<AutomationInput>,
) -> Result<(StatusCode, Json<Automation>), StatusCode> {
    validate_automation(&s, &input).await?;
    let automation = automation_from_input(input);
    s.automations.write().await.push(automation.clone());
    Ok((StatusCode::CREATED, Json(automation)))
}
pub(crate) async fn update_automation(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AutomationInput>,
) -> Result<Json<Automation>, StatusCode> {
    validate_automation(&s, &input).await?;
    let mut automations = s.automations.write().await;
    let current = automations
        .iter_mut()
        .find(|a| a.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let updated = Automation {
        id,
        name: input.name,
        enabled: input.enabled,
        trigger: input.trigger,
        conditions: input.conditions,
        actions: input.actions,
        cooldown_seconds: input.cooldown_seconds,
        policy: input.policy,
        last_run: current.last_run,
    };
    *current = updated.clone();
    Ok(Json(updated))
}
pub(crate) async fn delete_automation(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut items = s.automations.write().await;
    let before = items.len();
    items.retain(|a| a.id != id);
    if items.len() == before {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
pub(crate) async fn automation_runs(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Json<Vec<AutomationRun>> {
    Json(
        s.runs
            .read()
            .await
            .iter()
            .filter(|r| r.automation_id == id)
            .cloned()
            .collect(),
    )
}
pub(crate) async fn validate_automation(
    s: &AppState,
    input: &AutomationInput,
) -> Result<(), StatusCode> {
    let supports_sustained_state = matches!(
        input.trigger,
        AutomationTrigger::NumericAbove { .. }
            | AutomationTrigger::NumericBelow { .. }
            | AutomationTrigger::BooleanBecameTrue { .. }
            | AutomationTrigger::BooleanBecameFalse { .. }
    );
    let supports_hysteresis = matches!(
        input.trigger,
        AutomationTrigger::NumericAbove { .. } | AutomationTrigger::NumericBelow { .. }
    );
    if input.name.trim().is_empty()
        || input.actions.is_empty()
        || input.cooldown_seconds > 86_400
        || input.policy.for_seconds > 86_400
        || !input.policy.hysteresis.is_finite()
        || !(0.0..=1_000_000.0).contains(&input.policy.hysteresis)
        || !(1..=86_400).contains(&input.policy.max_runtime_seconds)
        || input.policy.retry_attempts > 10
        || input.policy.retry_delay_seconds > 3_600
        || (input.policy.for_seconds > 0 && !supports_sustained_state)
        || (input.policy.hysteresis > 0.0 && !supports_hysteresis)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let camera_ids = s
        .cameras
        .read()
        .await
        .iter()
        .map(|camera| camera.id.clone())
        .collect::<HashSet<_>>();
    let home = s.home.read().await;
    let capabilities = home
        .rooms
        .iter()
        .flat_map(|r| &r.devices)
        .flat_map(|d| &d.capabilities)
        .map(|capability| (capability.id, capability.clone()))
        .collect::<HashMap<_, _>>();
    let automatically_controllable_capability_ids = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| device.metadata.control_policy().allows_automatic_control())
        .flat_map(|device| &device.capabilities)
        .map(|capability| capability.id)
        .collect::<HashSet<_>>();
    let capability_ids = capabilities.keys().copied().collect::<HashSet<_>>();
    let room_ids = home
        .rooms
        .iter()
        .map(|room| room.id)
        .collect::<HashSet<_>>();
    let speech_device_ids = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| {
            device.metadata.control_policy().allows_automatic_control()
                && crate::tts_service::is_speech_renderer(device)
        })
        .map(|device| device.id)
        .collect::<HashSet<_>>();
    let trigger_valid = match &input.trigger {
        AutomationTrigger::CapabilityChanged { capability_id } => {
            capability_ids.contains(capability_id)
        }
        AutomationTrigger::NumericAbove {
            capability_id,
            value,
        }
        | AutomationTrigger::NumericBelow {
            capability_id,
            value,
        } => capabilities
            .get(capability_id)
            .is_some_and(|capability| capability.value.number().is_some() && value.is_finite()),
        AutomationTrigger::BooleanBecameTrue { capability_id }
        | AutomationTrigger::BooleanBecameFalse { capability_id } => capabilities
            .get(capability_id)
            .is_some_and(|capability| capability.value.boolean().is_some()),
        AutomationTrigger::EventReceived {
            capability_id,
            value,
        } => capabilities.get(capability_id).is_some_and(|capability| {
            matches!(
                capability.kind,
                CapabilityKind::ButtonEvent | CapabilityKind::DimmerEvent
            ) && matches!(capability.value, CapabilityValue::Text(_))
                && value.as_ref().is_none_or(|value| !value.trim().is_empty())
        }),
        AutomationTrigger::Time { time, days } => {
            NaiveTime::parse_from_str(time, "%H:%M").is_ok()
                && days.iter().all(|day| {
                    ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
                        .contains(&day.to_lowercase().as_str())
                })
        }
        AutomationTrigger::HouseholdModeChanged { .. } => true,
        AutomationTrigger::CameraEvent {
            camera_id,
            kind,
            detection,
        } => {
            let camera_valid = camera_id
                .as_ref()
                .is_none_or(|camera_id| camera_ids.contains(camera_id));
            camera_valid && (kind.is_some() || detection.is_some())
        }
        AutomationTrigger::MediaPlayback { device_name, .. } => device_name
            .as_ref()
            .is_none_or(|device_name| !device_name.trim().is_empty()),
        AutomationTrigger::Manual => true,
    };
    let conditions_valid = input
        .conditions
        .iter()
        .all(|condition| automation_condition_is_valid(condition, &capabilities, &room_ids));
    drop(home);
    let scene_ids = s
        .scenes
        .read()
        .await
        .iter()
        .map(|scene| scene.id)
        .collect::<HashSet<_>>();
    let actions_valid = input.actions.iter().all(|action| {
        automation_action_is_valid(
            action,
            &capabilities,
            &room_ids,
            &scene_ids,
            &speech_device_ids,
            &automatically_controllable_capability_ids,
            0,
        )
    });
    if !trigger_valid || !conditions_valid || !actions_valid {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

fn automation_condition_is_valid(
    condition: &AutomationCondition,
    capabilities: &HashMap<Uuid, Capability>,
    room_ids: &HashSet<Uuid>,
) -> bool {
    match condition {
        AutomationCondition::Comparison {
            capability_id,
            value,
            ..
        } => capabilities
            .get(capability_id)
            .is_some_and(|capability| capability.accepts(value)),
        AutomationCondition::CapabilityComparison {
            left_capability_id,
            right_capability_id,
            margin,
            ..
        } => {
            margin.is_finite()
                && *margin >= 0.0
                && [left_capability_id, right_capability_id].iter().all(|id| {
                    capabilities
                        .get(id)
                        .is_some_and(|capability| capability.value.number().is_some())
                })
        }
        AutomationCondition::RoomOccupancy { room_id, .. } => room_ids.contains(room_id),
        AutomationCondition::TimeRange { start, end } => {
            NaiveTime::parse_from_str(start, "%H:%M").is_ok()
                && NaiveTime::parse_from_str(end, "%H:%M").is_ok()
        }
        AutomationCondition::HouseholdMode { .. } => true,
        AutomationCondition::SunBelowHorizon { offset_minutes } => {
            (-180..=180).contains(offset_minutes)
        }
    }
}

fn automation_action_is_valid(
    action: &AutomationAction,
    capabilities: &HashMap<Uuid, Capability>,
    room_ids: &HashSet<Uuid>,
    scene_ids: &HashSet<Uuid>,
    speech_device_ids: &HashSet<Uuid>,
    automatically_controllable_capability_ids: &HashSet<Uuid>,
    depth: usize,
) -> bool {
    if depth > 4 {
        return false;
    }
    match action {
        AutomationAction::SetCapability {
            capability_id,
            value,
            ..
        } => capability_allows_automation(
            capability_id,
            value,
            capabilities,
            automatically_controllable_capability_ids,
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
        AutomationAction::SpeakAnnouncement {
            device_id,
            message,
            language,
            ..
        } => {
            speech_device_ids.contains(device_id)
                && (1..=1_000).contains(&message.chars().count())
                && language
                    .as_deref()
                    .is_none_or(crate::integrations::google_translate::supported_language)
        }
        AutomationAction::CreateNotification { title, message, .. } => {
            title
                .as_ref()
                .is_none_or(|title| !title.trim().is_empty() && title.chars().count() <= 80)
                && !message.trim().is_empty()
                && message.chars().count() <= 4_000
        }
        AutomationAction::LogEvent { message } => !message.trim().is_empty(),
        AutomationAction::Delay { seconds } => *seconds <= 86_400,
        AutomationAction::WaitUntil {
            condition,
            timeout_seconds,
        } => {
            (1..=86_400).contains(timeout_seconds)
                && automation_condition_is_valid(condition, capabilities, room_ids)
        }
        AutomationAction::Choose {
            condition,
            then_actions,
            else_actions,
        } => automation_choice_is_valid(
            condition,
            then_actions,
            else_actions,
            capabilities,
            room_ids,
            scene_ids,
            speech_device_ids,
            automatically_controllable_capability_ids,
            depth,
        ),
    }
}

fn capability_allows_automation(
    capability_id: &Uuid,
    value: &CapabilityValue,
    capabilities: &HashMap<Uuid, Capability>,
    automatically_controllable_capability_ids: &HashSet<Uuid>,
) -> bool {
    capabilities.get(capability_id).is_some_and(|capability| {
        automatically_controllable_capability_ids.contains(capability_id)
            && capability.writable
            && capability.accepts(value)
    })
}

#[allow(clippy::too_many_arguments)]
fn automation_choice_is_valid(
    condition: &AutomationCondition,
    then_actions: &[AutomationAction],
    else_actions: &[AutomationAction],
    capabilities: &HashMap<Uuid, Capability>,
    room_ids: &HashSet<Uuid>,
    scene_ids: &HashSet<Uuid>,
    speech_device_ids: &HashSet<Uuid>,
    automatically_controllable_capability_ids: &HashSet<Uuid>,
    depth: usize,
) -> bool {
    automation_condition_is_valid(condition, capabilities, room_ids)
        && !then_actions.is_empty()
        && then_actions.len() + else_actions.len() <= 128
        && then_actions.iter().chain(else_actions).all(|nested| {
            automation_action_is_valid(
                nested,
                capabilities,
                room_ids,
                scene_ids,
                speech_device_ids,
                automatically_controllable_capability_ids,
                depth + 1,
            )
        })
}
