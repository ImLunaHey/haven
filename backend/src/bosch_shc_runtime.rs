use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use serde_json::Value;
use tokio::{
    sync::{RwLock, watch},
    task::JoinHandle,
};

use crate::{
    AppState, DeviceControlPolicy, RealtimeEvent,
    config::{BoschShcConfig, BoschShcControllerConfig},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::bosch_shc::{self, BoschShcError, DeviceSnapshot, EventOutcome},
};

const PROTOCOL: &str = "bosch_shc";

#[derive(Clone)]
pub(crate) struct BoschShcRuntimeState {
    pub(crate) status: Arc<RwLock<String>>,
    pub(crate) controller_status: Arc<RwLock<HashMap<String, String>>>,
    pub(crate) devices: Arc<RwLock<HashMap<String, DeviceSnapshot>>>,
    pub(crate) clients: Arc<RwLock<HashMap<String, Arc<bosch_shc::Client>>>>,
}

impl Default for BoschShcRuntimeState {
    fn default() -> Self {
        Self {
            status: Arc::new(RwLock::new("disabled".into())),
            controller_status: Arc::new(RwLock::new(HashMap::new())),
            devices: Arc::new(RwLock::new(HashMap::new())),
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

pub(crate) async fn adapter(state: AppState) {
    let mut previous: Option<BoschShcConfig> = None;
    let mut tasks: Vec<(watch::Sender<bool>, JoinHandle<()>)> = Vec::new();
    loop {
        let config = state.config.load().bosch_shc.clone();
        if previous.as_ref() != Some(&config) {
            for (stop, task) in tasks.drain(..) {
                let _ = stop.send(true);
                tokio::spawn(async move {
                    let mut task = task;
                    if tokio::time::timeout(Duration::from_secs(20), &mut task)
                        .await
                        .is_err()
                    {
                        task.abort();
                    }
                });
            }
            state.bosch_shc.clients.write().await.clear();
            state.bosch_shc.controller_status.write().await.clear();
            clear_discovery(&state).await;
            if !config.enabled {
                *state.bosch_shc.status.write().await = "disabled".into();
                state.bosch_shc.devices.write().await.clear();
            } else {
                *state.bosch_shc.status.write().await = "connecting".into();
                for controller in config.controllers.clone() {
                    let (stop, receiver) = watch::channel(false);
                    let state = state.clone();
                    let config = config.clone();
                    let task = tokio::spawn(async move {
                        run_controller(state, config, controller, receiver).await;
                    });
                    tasks.push((stop, task));
                }
            }
            previous = Some(config);
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn run_controller(
    state: AppState,
    config: BoschShcConfig,
    controller: BoschShcControllerConfig,
    mut stop: watch::Receiver<bool>,
) {
    let client = match client_for(&state, &controller, config.timeout_seconds).await {
        Ok(client) => client,
        Err(error) => {
            record_failure(&state, &controller.id, &error).await;
            return;
        }
    };
    if let Err(error) = refresh_controller(&state, &controller.id, &client).await {
        record_failure(&state, &controller.id, &error).await;
    }
    loop {
        if *stop.borrow() {
            return;
        }
        let poll_id = match client.subscribe().await {
            Ok(id) => id,
            Err(error) => {
                record_failure(&state, &controller.id, &error).await;
                tokio::select! {
                    _ = stop.changed() => return,
                    _ = tokio::time::sleep(Duration::from_secs(3)) => {}
                }
                continue;
            }
        };
        if let Err(error) = refresh_controller(&state, &controller.id, &client).await {
            record_failure(&state, &controller.id, &error).await;
        }
        let subscribed = Instant::now();
        let mut refreshed = Instant::now();
        loop {
            if subscribed.elapsed() >= Duration::from_secs(23 * 60 * 60) {
                break;
            }
            let result = tokio::select! {
                _ = stop.changed() => {
                    let _ = client.unsubscribe(&poll_id).await;
                    return;
                }
                result = client.long_poll(&poll_id, config.long_poll_seconds) => result,
            };
            match result {
                Ok(events) => {
                    if process_events(&state, &controller.id, &events).await
                        && let Err(error) =
                            refresh_controller(&state, &controller.id, &client).await
                    {
                        record_failure(&state, &controller.id, &error).await;
                    }
                    set_controller_status(&state, &controller.id, "connected").await;
                }
                Err(error) => {
                    record_failure(&state, &controller.id, &error).await;
                    break;
                }
            }
            if refreshed.elapsed() >= Duration::from_secs(config.poll_seconds) {
                if let Err(error) = refresh_controller(&state, &controller.id, &client).await {
                    record_failure(&state, &controller.id, &error).await;
                }
                refreshed = Instant::now();
            }
        }
        let _ = client.unsubscribe(&poll_id).await;
    }
}

pub(crate) async fn client_for(
    state: &AppState,
    controller: &BoschShcControllerConfig,
    timeout_seconds: u64,
) -> Result<Arc<bosch_shc::Client>, BoschShcError> {
    if let Some(client) = state
        .bosch_shc
        .clients
        .read()
        .await
        .get(&controller.id)
        .cloned()
    {
        return Ok(client);
    }
    let client = Arc::new(bosch_shc::Client::new(controller, timeout_seconds)?);
    let mut clients = state.bosch_shc.clients.write().await;
    Ok(clients
        .entry(controller.id.clone())
        .or_insert_with(|| client.clone())
        .clone())
}

async fn refresh_controller(
    state: &AppState,
    controller_id: &str,
    client: &bosch_shc::Client,
) -> Result<(), BoschShcError> {
    let inventory = client.inventory().await?;
    if inventory.skipped_devices > 0 {
        tracing::warn!(controller = %controller_id, skipped = inventory.skipped_devices, "Bosch controller returned malformed device entries");
    }
    let current = inventory
        .devices
        .into_iter()
        .map(|device| (device.identity(), device))
        .collect::<HashMap<_, _>>();
    mark_controller_missing(state, controller_id, &current).await;
    for device in current.values() {
        publish(state, device).await;
    }
    state
        .bosch_shc
        .devices
        .write()
        .await
        .retain(|_, device| device.controller_config_id != controller_id);
    state.bosch_shc.devices.write().await.extend(current);
    set_controller_status(state, controller_id, "connected").await;
    Ok(())
}

async fn process_events(state: &AppState, controller_id: &str, values: &[Value]) -> bool {
    let mut events = Vec::new();
    for value in values {
        collect_events(value, &mut events);
    }
    let mut refresh = false;
    let mut updated = Vec::new();
    {
        let mut devices = state.bosch_shc.devices.write().await;
        for event in events {
            if event.get("@type").and_then(Value::as_str) != Some("DeviceServiceData") {
                refresh = true;
                continue;
            }
            let mut matched = false;
            for device in devices
                .values_mut()
                .filter(|device| device.controller_config_id == controller_id)
            {
                match device.merge_event(event) {
                    EventOutcome::Updated => {
                        updated.push(device.clone());
                        matched = true;
                        break;
                    }
                    EventOutcome::RefreshRequired => {
                        refresh = true;
                        matched = true;
                        break;
                    }
                    EventOutcome::Ignored => {}
                }
            }
            if !matched {
                refresh = true;
            }
        }
    }
    for device in updated {
        publish(state, &device).await;
    }
    refresh
}

fn collect_events<'a>(value: &'a Value, output: &mut Vec<&'a Value>) {
    if value.get("@type").is_some() {
        output.push(value);
        return;
    }
    if let Some(values) = value.as_array() {
        for value in values {
            collect_events(value, output);
        }
    }
    if let Some(values) = value.get("params").and_then(Value::as_array) {
        for value in values {
            collect_events(value, output);
        }
    }
}

pub(crate) async fn ingest_confirmed_device(state: &AppState, device: DeviceSnapshot) {
    state
        .bosch_shc
        .devices
        .write()
        .await
        .insert(device.identity(), device.clone());
    publish(state, &device).await;
}

async fn publish(state: &AppState, device: &DeviceSnapshot) {
    let address = bosch_shc::device_address(device);
    ingest_observations_with_metadata(
        state,
        &address,
        &device.name,
        PROTOCOL,
        None,
        Some("Bosch".into()),
        device.model.clone(),
        bosch_shc::observations(device),
    )
    .await;
    if matches!(
        device.id.as_str(),
        "intrusion-system" | "water-alarm-system"
    ) {
        enforce_protected_control(state, &address).await;
    }
}

async fn enforce_protected_control(state: &AppState, address: &str) {
    let changed = {
        let mut home = state.home.write().await;
        home.devices_mut()
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .is_some_and(|device| {
                if matches!(
                    device.metadata.control_policy,
                    Some(DeviceControlPolicy::MonitorOnly | DeviceControlPolicy::Protected)
                ) {
                    false
                } else {
                    device.metadata.control_policy = Some(DeviceControlPolicy::Protected);
                    true
                }
            })
    };
    if changed {
        let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    }
}

async fn mark_controller_missing(
    state: &AppState,
    controller_id: &str,
    current: &HashMap<String, DeviceSnapshot>,
) {
    let missing = state
        .bosch_shc
        .devices
        .read()
        .await
        .values()
        .filter(|device| {
            device.controller_config_id == controller_id
                && !current.contains_key(&device.identity())
        })
        .map(bosch_shc::device_address)
        .collect::<Vec<_>>();
    for address in missing {
        ingest_availability(state, &address, false, PROTOCOL).await;
    }
}

async fn clear_discovery(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != PROTOCOL);
}

async fn record_failure(state: &AppState, controller_id: &str, error: &BoschShcError) {
    tracing::warn!(%error, controller = %controller_id, "Bosch controller event or refresh failed; retrying");
    let status = if matches!(error, BoschShcError::Authentication) {
        "authentication_required"
    } else {
        "error"
    };
    set_controller_status(state, controller_id, status).await;
}

async fn set_controller_status(state: &AppState, controller_id: &str, value: &str) {
    let statuses = {
        let mut statuses = state.bosch_shc.controller_status.write().await;
        statuses.insert(controller_id.into(), value.into());
        statuses.values().cloned().collect::<Vec<_>>()
    };
    *state.bosch_shc.status.write().await =
        if statuses.iter().all(|status| status == "connected") {
            "connected"
        } else if statuses.iter().any(|status| status == "connected") {
            "degraded"
        } else if statuses
            .iter()
            .any(|status| status == "authentication_required")
        {
            "authentication_required"
        } else {
            "error"
        }
        .into();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn event_collector_unwraps_json_rpc_params() {
        let value =
            json!({"jsonrpc":"2.0","params":[{"@type":"DeviceServiceData","deviceId":"one"}]});
        let mut output = Vec::new();
        collect_events(&value, &mut output);
        assert_eq!(output.len(), 1);
        assert_eq!(output[0]["deviceId"], "one");
    }
}
