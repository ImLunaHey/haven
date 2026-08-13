use crate::{
    state_engine::{apply_event, persist_device_timeline},
    *,
};

mod transports;

struct CapabilityCommandTarget {
    protocol: Option<String>,
    address: Option<String>,
    capability: Capability,
    control_policy: DeviceControlPolicy,
}

pub(crate) async fn command(
    State(s): State<AppState>,
    Path((id, cap)): Path<(Uuid, Uuid)>,
    Json(cmd): Json<Command>,
) -> Result<axum::response::Response, StatusCode> {
    dispatch_capability_command(&s, id, cap, cmd.value, "api")
        .await
        .map(|event| match event {
            Some(event) => Json(event).into_response(),
            None => (
                StatusCode::ACCEPTED,
                Json(serde_json::json!({"status":"sent"})),
            )
                .into_response(),
        })
}

pub(crate) async fn protected_command(
    State(s): State<AppState>,
    Path((id, cap)): Path<(Uuid, Uuid)>,
    Json(cmd): Json<Command>,
) -> Result<axum::response::Response, StatusCode> {
    dispatch_capability_command_with_policy(&s, id, cap, cmd.value, "protected_api", true)
        .await
        .map(|event| match event {
            Some(event) => Json(event).into_response(),
            None => (
                StatusCode::ACCEPTED,
                Json(serde_json::json!({"status":"sent"})),
            )
                .into_response(),
        })
}

pub(crate) async fn dispatch_capability_command(
    s: &AppState,
    id: Uuid,
    cap: Uuid,
    value: CapabilityValue,
    source: &str,
) -> Result<Option<DeviceEvent>, StatusCode> {
    dispatch_capability_command_with_policy(s, id, cap, value, source, false).await
}

async fn dispatch_capability_command_with_policy(
    s: &AppState,
    id: Uuid,
    cap: Uuid,
    value: CapabilityValue,
    source: &str,
    protected_override: bool,
) -> Result<Option<DeviceEvent>, StatusCode> {
    let integration = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == id)
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == cap && capability.writable)
                    .map(|capability| CapabilityCommandTarget {
                        protocol: device.metadata.protocol.clone(),
                        address: device.metadata.address.clone(),
                        capability: capability.clone(),
                        control_policy: device.metadata.control_policy(),
                    })
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    if !integration
        .control_policy
        .allows_command(protected_override)
    {
        return Err(StatusCode::FORBIDDEN);
    }
    if !integration.capability.accepts(&value) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if transports::dispatch(s, &integration, &value).await? {
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    apply_local_capability_command(s, id, cap, &integration.capability.kind, value, source)
        .await
        .map(Some)
}

async fn record_device_command(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: CapabilityValue,
    source: &str,
) {
    persist_device_timeline(
        state,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id,
            event_type: "device_command_sent".into(),
            capability_id: Some(capability_id),
            capability_name: None,
            value: Some(value),
            source: source.into(),
            timestamp: Utc::now(),
        },
    )
    .await;
}

async fn apply_local_capability_command(
    s: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    kind: &CapabilityKind,
    value: CapabilityValue,
    source: &str,
) -> Result<DeviceEvent, StatusCode> {
    let state_update = cleaner_state_for_command(kind, &value);
    let event = apply_event(s, device_id, capability_id, value, source).await?;
    let Some((state_kind, state_value)) = state_update else {
        return Ok(event);
    };
    let state_capability_id = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == device_id)
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.kind == state_kind)
                    .map(|capability| capability.id)
            })
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
    };
    apply_event(
        s,
        device_id,
        state_capability_id,
        CapabilityValue::Text(state_value.into()),
        source,
    )
    .await?;
    if state_value == "returning" {
        let state = s.clone();
        let completion_source = source.to_string();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let still_returning = {
                let home = state.home.read().await;
                home.rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .find(|device| device.id == device_id)
                    .and_then(|device| {
                        device
                            .capabilities
                            .iter()
                            .find(|capability| capability.id == state_capability_id)
                    })
                    .is_some_and(|capability| {
                        capability.value == CapabilityValue::Text("returning".into())
                    })
            };
            if still_returning {
                let _ = apply_event(
                    &state,
                    device_id,
                    state_capability_id,
                    CapabilityValue::Text("docked".into()),
                    &completion_source,
                )
                .await;
            }
        });
    }
    Ok(event)
}

fn cleaner_state_for_command(
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<(CapabilityKind, &'static str)> {
    match (kind, value) {
        (CapabilityKind::VacuumCommand, CapabilityValue::Text(command)) => match command.as_str() {
            "start" | "clean_spot" => Some((CapabilityKind::VacuumState, "cleaning")),
            "pause" => Some((CapabilityKind::VacuumState, "paused")),
            "stop" => Some((CapabilityKind::VacuumState, "idle")),
            "return_home" => Some((CapabilityKind::VacuumState, "returning")),
            "locate" => None,
            _ => None,
        },
        (CapabilityKind::VacuumAreas, CapabilityValue::TextList(_)) => {
            Some((CapabilityKind::VacuumState, "cleaning"))
        }
        (CapabilityKind::LawnMowerCommand, CapabilityValue::Text(command)) => {
            match command.as_str() {
                "start_mowing" => Some((CapabilityKind::LawnMowerState, "mowing")),
                "pause" => Some((CapabilityKind::LawnMowerState, "paused")),
                "dock" => Some((CapabilityKind::LawnMowerState, "returning")),
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaner_commands_translate_to_domain_state_transitions() {
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumCommand,
                &CapabilityValue::Text("start".into()),
            ),
            Some((CapabilityKind::VacuumState, "cleaning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumAreas,
                &CapabilityValue::TextList(vec!["Lounge".into(), "Kitchen".into()]),
            ),
            Some((CapabilityKind::VacuumState, "cleaning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::LawnMowerCommand,
                &CapabilityValue::Text("dock".into()),
            ),
            Some((CapabilityKind::LawnMowerState, "returning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumCommand,
                &CapabilityValue::Text("locate".into()),
            ),
            None
        );
    }
}
