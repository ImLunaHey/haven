use crate::{
    AppState,
    automation_transition_runtime::StateTransition,
    device_command::dispatch_capability_command,
    domain::{CapabilityValue, DeviceEvent, DeviceTimelineEvent, HelperKind, RealtimeEvent},
    helpers::{self, Observation},
    history::HistoryPoint,
    notification_runtime::create_notification,
};
use axum::http::StatusCode;
use chrono::Utc;
use std::collections::{HashMap, HashSet, VecDeque};
use tokio::sync::mpsc;
use uuid::Uuid;

pub(crate) struct ControllerCommand {
    device_id: Uuid,
    capability_id: Uuid,
    value: bool,
}

pub(crate) async fn apply_event(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: CapabilityValue,
    source: &str,
) -> Result<DeviceEvent, StatusCode> {
    let first = apply_event_once(state, device_id, capability_id, value, source).await?;
    propagate_helper_updates(state, capability_id).await?;
    Ok(first)
}

async fn propagate_helper_updates(state: &AppState, capability_id: Uuid) -> Result<(), StatusCode> {
    let mut changed = VecDeque::from([capability_id]);
    let mut applied = 0usize;
    while let Some(source_id) = changed.pop_front() {
        if applied >= 64 {
            tracing::warn!("derived helper update limit reached");
            break;
        }
        for (device_id, capability_id, value) in calculated_helper_updates(state, source_id).await {
            let behavior = helper_behavior(state, device_id).await;
            apply_event_once(state, device_id, capability_id, value.clone(), "helper").await?;
            changed.push_back(capability_id);
            applied += 1;
            apply_helper_behavior(state, behavior, &value).await;
        }
    }
    Ok(())
}

async fn apply_helper_behavior(
    state: &AppState,
    behavior: Option<(HelperKind, Option<Uuid>, String)>,
    value: &CapabilityValue,
) {
    if let Some((HelperKind::Alert, _, name)) = behavior.as_ref()
        && value.boolean() == Some(true)
    {
        create_notification(state, format!("{name} is active.")).await;
    }
    let Some((kind, Some(capability_id), _)) = behavior else {
        return;
    };
    if !matches!(
        kind,
        HelperKind::GenericThermostat | HelperKind::GenericHygrostat
    ) {
        return;
    }
    if let Some(value) = value.boolean()
        && let Some(device_id) = capability_device_id(state, capability_id).await
    {
        let _ = state.controller_tx.send(ControllerCommand {
            device_id,
            capability_id,
            value,
        });
    }
}

pub(crate) async fn controller_command_engine(
    state: AppState,
    mut commands: mpsc::UnboundedReceiver<ControllerCommand>,
) {
    while let Some(command) = commands.recv().await {
        if let Err(status) = dispatch_capability_command(
            &state,
            command.device_id,
            command.capability_id,
            CapabilityValue::Boolean(command.value),
            "helper_controller",
        )
        .await
        {
            tracing::warn!(%status, capability_id = %command.capability_id, "helper controller command failed");
        }
    }
}

async fn helper_behavior(
    state: &AppState,
    device_id: Uuid,
) -> Option<(HelperKind, Option<Uuid>, String)> {
    state
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| device.id == device_id)
        .and_then(|device| {
            device.metadata.helper.as_ref().map(|helper| {
                (
                    helper.kind,
                    helper.actuator_capability_id,
                    device.name.clone(),
                )
            })
        })
}

async fn capability_device_id(state: &AppState, capability_id: Uuid) -> Option<Uuid> {
    state
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| {
            device
                .capabilities
                .iter()
                .any(|capability| capability.id == capability_id)
        })
        .map(|device| device.id)
}

pub(crate) async fn calculated_helper_updates(
    state: &AppState,
    changed_capability_id: Uuid,
) -> Vec<(Uuid, Uuid, CapabilityValue)> {
    let home = state.home.read().await;
    let current = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .map(|capability| (capability.id, capability.value.clone()))
        .collect::<HashMap<_, _>>();
    let candidates = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter_map(|device| {
            let definition = device.metadata.helper.as_ref()?;
            definition
                .source_capability_ids
                .contains(&changed_capability_id)
                .then(|| {
                    let capability = definition
                        .output_capability_id
                        .and_then(|id| {
                            device
                                .capabilities
                                .iter()
                                .find(|capability| capability.id == id)
                        })
                        .or_else(|| device.capabilities.first())?;
                    Some((
                        device.id,
                        capability.id,
                        capability.value.clone(),
                        definition.clone(),
                    ))
                })?
        })
        .collect::<Vec<_>>();
    drop(home);
    let history = helper_history(state, &candidates).await;
    candidates
        .into_iter()
        .filter_map(|(device_id, capability_id, previous, definition)| {
            let next = helpers::evaluate(&definition, &current, &history)?;
            (!capability_values_equal(&previous, &next)).then_some((device_id, capability_id, next))
        })
        .collect()
}

async fn helper_history(
    state: &AppState,
    candidates: &[(Uuid, Uuid, CapabilityValue, crate::domain::HelperDefinition)],
) -> HashMap<Uuid, Vec<Observation>> {
    let wanted = candidates
        .iter()
        .flat_map(|(_, _, _, definition)| &definition.source_capability_ids)
        .copied()
        .collect::<HashSet<_>>();
    let mut history = HashMap::<Uuid, Vec<Observation>>::new();
    for point in state.history.read().await.iter() {
        if wanted.contains(&point.capability_id) {
            history
                .entry(point.capability_id)
                .or_default()
                .push(Observation {
                    timestamp: point.timestamp,
                    value: point.value,
                });
        }
    }
    history
}

pub(crate) fn capability_values_equal(left: &CapabilityValue, right: &CapabilityValue) -> bool {
    match (left, right) {
        (CapabilityValue::Number(left), CapabilityValue::Number(right)) => {
            (left - right).abs() < 0.000_001
        }
        _ => left == right,
    }
}

async fn apply_event_once(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: CapabilityValue,
    source: &str,
) -> Result<DeviceEvent, StatusCode> {
    let event = DeviceEvent {
        event_id: Uuid::new_v4(),
        device_id,
        capability_id,
        value: value.clone(),
        timestamp: Utc::now(),
        source: source.into(),
    };
    let previous = update_current_state(state, device_id, capability_id, &value).await?;
    let history_value = history_value(&value);
    if let Some(number) = history_value {
        record_history(state, capability_id, event.timestamp, number).await;
    }
    persist_device_timeline(state, timeline_event(&event)).await;
    persist_history(state, &event, history_value).await;
    let _ = state.tx.send(RealtimeEvent::StateChanged {
        event: event.clone(),
    });
    let _ = state.automation_tx.send(StateTransition {
        capability_id,
        previous,
        current: value,
    });
    Ok(event)
}

async fn update_current_state(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: &CapabilityValue,
) -> Result<CapabilityValue, StatusCode> {
    let mut home = state.home.write().await;
    let capability = home
        .rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .find(|device| device.id == device_id)
        .and_then(|device| {
            device
                .capabilities
                .iter_mut()
                .find(|capability| capability.id == capability_id)
        })
        .ok_or(StatusCode::NOT_FOUND)?;
    if !capability.accepts(value) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let previous = capability.value.clone();
    capability.value = value.clone();
    Ok(previous)
}

fn history_value(value: &CapabilityValue) -> Option<f64> {
    value
        .number()
        .or_else(|| value.boolean().map(|value| if value { 1.0 } else { 0.0 }))
}

async fn record_history(
    state: &AppState,
    capability_id: Uuid,
    timestamp: chrono::DateTime<Utc>,
    value: f64,
) {
    let mut history = state.history.write().await;
    if history.len() >= 10_000 {
        history.pop_front();
    }
    history.push_back(HistoryPoint {
        capability_id,
        timestamp,
        value,
    });
}

fn timeline_event(event: &DeviceEvent) -> DeviceTimelineEvent {
    DeviceTimelineEvent {
        id: event.event_id,
        device_id: event.device_id,
        event_type: "device_state_changed".into(),
        capability_id: Some(event.capability_id),
        capability_name: None,
        value: Some(event.value.clone()),
        source: event.source.clone(),
        timestamp: event.timestamp,
    }
}

async fn persist_history(state: &AppState, event: &DeviceEvent, value: Option<f64>) {
    let (Some(pool), Some(value)) = (&state.pool, value) else {
        return;
    };
    if let Err(error) = sqlx::query(
        "INSERT INTO sensor_history (capability_id,recorded_at,value) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
    )
    .bind(event.capability_id)
    .bind(event.timestamp)
    .bind(value)
    .execute(pool)
    .await
    {
        tracing::warn!(%error, "history persistence failed");
    }
}

pub(crate) async fn persist_device_timeline(state: &AppState, event: DeviceTimelineEvent) {
    {
        let mut events = state.device_events.write().await;
        if events.len() >= 1_000 {
            events.pop_front();
        }
        events.push_back(event.clone());
    }
    let Some(pool) = &state.pool else {
        return;
    };
    let value = event
        .value
        .as_ref()
        .and_then(|value| serde_json::to_value(value).ok());
    if let Err(error) = sqlx::query(
        "INSERT INTO events (id,event_type,device_id,capability_id,value,source,created_at) VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (id) DO NOTHING",
    )
    .bind(event.id)
    .bind(&event.event_type)
    .bind(event.device_id)
    .bind(event.capability_id)
    .bind(value)
    .bind(&event.source)
    .bind(event.timestamp)
    .execute(pool)
    .await
    {
        tracing::warn!(%error, "device timeline persistence failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_equality_tolerates_storage_noise() {
        assert!(capability_values_equal(
            &CapabilityValue::Number(22.0),
            &CapabilityValue::Number(22.0 + 0.000_000_1),
        ));
        assert!(!capability_values_equal(
            &CapabilityValue::Number(22.0),
            &CapabilityValue::Number(22.1),
        ));
    }

    #[test]
    fn history_values_encode_booleans_but_not_text() {
        assert_eq!(history_value(&CapabilityValue::Boolean(true)), Some(1.0));
        assert_eq!(history_value(&CapabilityValue::Boolean(false)), Some(0.0));
        assert_eq!(history_value(&CapabilityValue::Text("on".into())), None);
    }
}
