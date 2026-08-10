mod activity_runtime;
mod adapter_api;
mod api;
mod api_routes;
mod app_state;
mod auth_api;
mod automation_api;
mod automation_catalog;
mod automation_conditions;
mod automation_runtime;
mod automation_transition_runtime;
mod automation_trigger_policy;
mod availability_runtime;
mod bluetooth_runtime;
mod bootstrap;
mod camera_api;
mod camera_automation_runtime;
mod camera_event_runtime;
mod checkpoint_runtime;
mod config;
mod config_runtime;
mod controller_api;
mod core_api;
mod device_api;
mod device_command;
mod device_insights;
mod device_mutation_api;
mod domain;
mod energy;
mod generic_camera_runtime;
mod health_api;
mod helper_runtime;
mod helpers;
mod history;
mod homekit;
mod household_api;
mod household_automation_runtime;
mod household_presence;
mod household_runtime;
mod integration_discovery_api;
mod integration_ingest;
mod integration_recipes;
pub mod integrations;
mod jellyfin_runtime;
mod local_sensors_runtime;
mod matter;
mod media_api;
mod mqtt_runtime;
mod network_probe_runtime;
mod notification_runtime;
mod nut_runtime;
mod realtime_api;
mod rest_runtime;
mod runtime_tasks;
mod scene_api;
mod scene_engine;
mod schedule_runtime;
mod seed;
mod service_monitor_runtime;
mod state;
mod state_engine;
mod storage;
mod structure_api;
mod system_monitor_runtime;
mod unifi_client;
mod unifi_runtime;
mod unifi_snapshot;
mod virtual_runtime;
mod weather_runtime;
mod zigbee;
mod zwave;
use app_state::{AppServices, AppState, AuthSession, BluetoothGattCommandTarget, MqttPublisher};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use auth_api::platform_snapshot;
use automation_api::validate_automation;
use automation_catalog::automation_from_input;
use automation_conditions::conditions_match;
use automation_runtime::{persist_platform_now, store_internal_notification};
use axum::{
    Json,
    body::{Body, to_bytes},
    extract::{Path, Query, Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use bluetooth_runtime::{
    bluetooth_gatt_command_key, encode_bluetooth_gatt_value, record_discovery,
};
use btleplug::{
    api::{
        Central, CentralEvent, CharPropFlags, Characteristic, Manager as _, Peripheral as _,
        ScanFilter, WriteType,
    },
    platform::Manager,
};
use chrono::{Duration, NaiveTime, Utc};
use config::Config;
use device_command::{command, dispatch_capability_command};
use device_insights::{
    build_device_diagnostics, device_integration_status, load_device_timeline,
    related_automation_ids, related_scene_ids,
};
use domain::*;
use futures::{StreamExt, future::BoxFuture};
use history::HistoryPoint;
use integration_ingest::ingest_observations;
use media_api::media_session_command;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use runtime_tasks::{RuntimeReceivers, spawn_runtime_tasks};
use scene_engine::{
    activate_scene, execute_scene, execute_scene_with_restore, restore_scene_point,
    valid_restore_key,
};
use serde::{Deserialize, Serialize};
use state::{capability_display_name, reconcile_device_observations};
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    sync::{Arc, atomic::Ordering},
};
use structure_api::valid_structure_name;
use tokio::sync::{Mutex, broadcast, mpsc};
use uuid::Uuid;

struct AutomationRunCompletion {
    id: Uuid,
    trigger: String,
    started_at: chrono::DateTime<Utc>,
    actions_executed: usize,
    errors: Vec<String>,
    status_override: Option<&'static str>,
}
#[derive(sqlx::FromRow)]
struct StoredDeviceTimelineEvent {
    id: Uuid,
    event_type: String,
    capability_id: Option<Uuid>,
    value: Option<serde_json::Value>,
    source: String,
    created_at: chrono::DateTime<Utc>,
}

#[derive(Deserialize)]
pub(crate) struct Command {
    value: CapabilityValue,
}
#[derive(Deserialize)]
pub(crate) struct ModeCommand {
    mode: HouseholdMode,
    duration_minutes: Option<i64>,
}
#[derive(Deserialize)]
pub(crate) struct AutomationInput {
    name: String,
    enabled: bool,
    trigger: AutomationTrigger,
    #[serde(default)]
    conditions: Vec<AutomationCondition>,
    #[serde(default)]
    actions: Vec<AutomationAction>,
    cooldown_seconds: u64,
    policy: AutomationPolicy,
}

#[derive(Deserialize)]
pub(crate) struct ClaimDeviceInput {
    address: String,
    room_id: Uuid,
    name: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct UpdateDeviceInput {
    name: String,
    room_id: Uuid,
}

#[derive(Deserialize)]
pub(crate) struct AreaInput {
    name: String,
}

#[derive(Deserialize)]
pub(crate) struct RoomInput {
    name: String,
    area_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct CalendarEventInput {
    title: String,
    start: chrono::DateTime<Utc>,
    end: chrono::DateTime<Utc>,
    #[serde(default)]
    all_day: bool,
    location: Option<String>,
}

#[derive(Deserialize)]
struct TodoInput {
    title: String,
    #[serde(default)]
    completed: bool,
    due: Option<chrono::DateTime<Utc>>,
}

#[derive(Deserialize)]
struct ConversationInput {
    text: String,
}

#[derive(Deserialize)]
struct WeatherQuery {
    hours: Option<usize>,
}

#[derive(Deserialize)]
pub(crate) struct LoginInput {
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct BackupBundle {
    format: String,
    version: u32,
    created_at: chrono::DateTime<Utc>,
    snapshot: storage::PlatformSnapshot,
    #[serde(default)]
    history: Vec<HistoryPoint>,
}

#[derive(Serialize)]
struct BackupSummary {
    restored_at: chrono::DateTime<Utc>,
    rooms: usize,
    devices: usize,
    automations: usize,
    scenes: usize,
    history_points: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Some(bootstrap) = bootstrap::initialize().await? else {
        return Ok(());
    };
    let config_path = bootstrap.config_path.clone();
    let (tx, _) = broadcast::channel(256);
    let zigbee = zigbee::ZigbeeService::new(&bootstrap.config.zigbee, tx.clone());
    let (automation_tx, automation_rx) = mpsc::unbounded_channel();
    let (controller_tx, controller_rx) = mpsc::unbounded_channel();
    let (zigbee_observation_tx, zigbee_observation_rx) = mpsc::unbounded_channel();
    let (matter_observation_tx, matter_observation_rx) = mpsc::unbounded_channel();
    let matter = matter::MatterService::new(&bootstrap.config.matter, matter_observation_tx);
    let (homekit_observation_tx, homekit_observation_rx) = mpsc::unbounded_channel();
    let homekit = homekit::HomeKitService::new(&bootstrap.config.homekit, homekit_observation_tx);
    let (zwave_observation_tx, zwave_observation_rx) = mpsc::unbounded_channel();
    let zwave = zwave::ZWaveService::new(&bootstrap.config.zwave, zwave_observation_tx);
    let (adapter_tx, _) = broadcast::channel(256);
    let state = AppState::new(
        bootstrap,
        AppServices {
            realtime: tx,
            automation: automation_tx,
            controller: controller_tx,
            adapter: adapter_tx,
            zigbee,
            matter,
            homekit,
            zwave,
        },
    );
    spawn_runtime_tasks(
        state.clone(),
        config_path,
        RuntimeReceivers {
            automation: automation_rx,
            controller: controller_rx,
            zigbee_sender: zigbee_observation_tx,
            zigbee: zigbee_observation_rx,
            matter: matter_observation_rx,
            homekit: homekit_observation_rx,
            zwave: zwave_observation_rx,
        },
    );
    let app = api::router(state.clone());
    let bind = state.config.load().server.bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind,"Haven backend ready");
    axum::serve(listener, app).await?;
    Ok(())
}
