mod activity_runtime;
mod adapter_api;
mod api;
mod api_routes;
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
use arc_swap::ArcSwap;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use auth_api::platform_snapshot;
use automation_api::validate_automation;
use automation_catalog::automation_from_input;
use automation_conditions::conditions_match;
use automation_runtime::{persist_platform_now, store_internal_notification};
use automation_transition_runtime::StateTransition;
use automation_trigger_policy::AutomationTriggerMemory;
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
use chrono::{DateTime, Duration, NaiveTime, Utc};
use config::Config;
use device_command::{command, dispatch_capability_command};
use device_insights::{
    build_device_diagnostics, device_integration_status, load_device_timeline,
    related_automation_ids, related_scene_ids,
};
use domain::*;
use energy::PoeEnergyLoad;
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
use sqlx::PgPool;
use state::{capability_display_name, reconcile_device_observations};
use state_engine::ControllerCommand;
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use structure_api::valid_structure_name;
use tokio::sync::{Mutex, RwLock, broadcast, mpsc};
use unifi_client::UnifiSession;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    home: Arc<RwLock<Home>>,
    scenes: Arc<RwLock<Vec<Scene>>>,
    automations: Arc<RwLock<Vec<Automation>>>,
    runs: Arc<RwLock<VecDeque<AutomationRun>>>,
    notifications: Arc<RwLock<VecDeque<Notification>>>,
    activity: Arc<RwLock<VecDeque<ActivityEntry>>>,
    calendar: Arc<RwLock<Vec<CalendarEvent>>>,
    todos: Arc<RwLock<Vec<TodoItem>>>,
    context: Arc<RwLock<HouseholdContext>>,
    history: Arc<RwLock<VecDeque<HistoryPoint>>>,
    device_events: Arc<RwLock<VecDeque<DeviceTimelineEvent>>>,
    certifications: Arc<RwLock<VecDeque<DeviceCertification>>>,
    cameras: Arc<RwLock<Vec<CameraDevice>>>,
    generic_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    camera_events: Arc<RwLock<VecDeque<CameraEvent>>>,
    protect_events_initialized: Arc<AtomicBool>,
    poe_loads: Arc<RwLock<Vec<PoeEnergyLoad>>>,
    tx: broadcast::Sender<RealtimeEvent>,
    automation_tx: mpsc::UnboundedSender<StateTransition>,
    controller_tx: mpsc::UnboundedSender<ControllerCommand>,
    adapter_tx: broadcast::Sender<integrations::AdapterCommand>,
    pool: Option<PgPool>,
    started: Instant,
    started_at: DateTime<Utc>,
    config: Arc<ArcSwap<Config>>,
    config_path: Option<Arc<PathBuf>>,
    config_write_lock: Arc<Mutex<()>>,
    discoveries: Arc<RwLock<VecDeque<integrations::DiscoveredDevice>>>,
    bluetooth_status: Arc<RwLock<String>>,
    mqtt_status: Arc<RwLock<String>>,
    unifi_status: Arc<RwLock<String>>,
    protect_status: Arc<RwLock<String>>,
    generic_camera_status: Arc<RwLock<String>>,
    rest_status: Arc<RwLock<String>>,
    nut_status: Arc<RwLock<String>>,
    moon_status: Arc<RwLock<String>>,
    protect_management_access: Arc<RwLock<ProtectManagementAccess>>,
    jellyfin_status: Arc<RwLock<String>>,
    weather_status: Arc<RwLock<String>>,
    ping_status: Arc<RwLock<String>>,
    wake_on_lan_status: Arc<RwLock<String>>,
    system_monitor_status: Arc<RwLock<String>>,
    local_sensors_status: Arc<RwLock<String>>,
    service_monitor_status: Arc<RwLock<String>>,
    weather_forecast: Arc<RwLock<Option<WeatherForecast>>>,
    media: Arc<RwLock<MediaOverview>>,
    media_library: Arc<RwLock<Vec<MediaItem>>>,
    jellyfin_initialized: Arc<AtomicBool>,
    scene_restore_points: Arc<RwLock<HashMap<String, Vec<SceneAction>>>>,
    unifi_session: Arc<Mutex<Option<UnifiSession>>>,
    network: Arc<RwLock<NetworkOverview>>,
    mqtt_client: Arc<RwLock<Option<MqttPublisher>>>,
    mqtt_discovery: Arc<RwLock<HashMap<String, integrations::MqttDiscoveryEntity>>>,
    bthome_counters: Arc<RwLock<HashMap<String, u32>>>,
    bluetooth_gatt_commands: Arc<RwLock<HashMap<String, BluetoothGattCommandTarget>>>,
    sessions: Arc<RwLock<HashMap<String, AuthSession>>>,
    login_failures: Arc<RwLock<HashMap<String, VecDeque<chrono::DateTime<Utc>>>>>,
    automation_trigger_memory: Arc<Mutex<HashMap<Uuid, AutomationTriggerMemory>>>,
    automation_run_tokens: Arc<Mutex<HashMap<Uuid, Uuid>>>,
    automation_run_locks: Arc<Mutex<HashMap<Uuid, Arc<Mutex<()>>>>>,
    pending_automations: Arc<RwLock<VecDeque<storage::PendingAutomationExecution>>>,
    zigbee: zigbee::ZigbeeService,
    matter: matter::MatterService,
    homekit: homekit::HomeKitService,
    zwave: zwave::ZWaveService,
}

#[derive(Clone)]
struct AuthSession {
    username: String,
    expires_at: chrono::DateTime<Utc>,
}
#[derive(Clone)]
struct MqttPublisher {
    client: AsyncClient,
    topic_prefix: String,
}
#[derive(Clone)]
struct BluetoothGattCommandTarget {
    peripheral: btleplug::platform::Peripheral,
    characteristic: Characteristic,
    codec: config::BluetoothGattCharacteristicConfig,
}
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
    let Some(bootstrap::Bootstrap {
        config,
        config_path,
        pool,
        snapshot,
        initial_activity,
        initial_context,
    }) = bootstrap::initialize().await?
    else {
        return Ok(());
    };
    let (tx, _) = broadcast::channel(256);
    let zigbee = zigbee::ZigbeeService::new(&config.zigbee, tx.clone());
    let (automation_tx, automation_rx) = mpsc::unbounded_channel();
    let (controller_tx, controller_rx) = mpsc::unbounded_channel();
    let (zigbee_observation_tx, zigbee_observation_rx) = mpsc::unbounded_channel();
    let (matter_observation_tx, matter_observation_rx) = mpsc::unbounded_channel();
    let matter = matter::MatterService::new(&config.matter, matter_observation_tx);
    let (homekit_observation_tx, homekit_observation_rx) = mpsc::unbounded_channel();
    let homekit = homekit::HomeKitService::new(&config.homekit, homekit_observation_tx);
    let (zwave_observation_tx, zwave_observation_rx) = mpsc::unbounded_channel();
    let zwave = zwave::ZWaveService::new(&config.zwave, zwave_observation_tx);
    let (adapter_tx, _) = broadcast::channel(256);
    let state_config_path = config_path.clone().map(Arc::new);
    let state = AppState {
        home: Arc::new(RwLock::new(snapshot.home)),
        scenes: Arc::new(RwLock::new(snapshot.scenes)),
        automations: Arc::new(RwLock::new(snapshot.automations)),
        runs: Arc::new(RwLock::new(snapshot.runs)),
        notifications: Arc::new(RwLock::new(snapshot.notifications)),
        activity: Arc::new(RwLock::new(initial_activity)),
        calendar: Arc::new(RwLock::new(snapshot.calendar)),
        todos: Arc::new(RwLock::new(snapshot.todos)),
        context: Arc::new(RwLock::new(initial_context)),
        history: Arc::new(RwLock::new(VecDeque::with_capacity(10000))),
        device_events: Arc::new(RwLock::new(VecDeque::with_capacity(1000))),
        certifications: Arc::new(RwLock::new(snapshot.certifications)),
        cameras: Arc::new(RwLock::new(Vec::new())),
        generic_cameras: Arc::new(RwLock::new(Vec::new())),
        camera_events: Arc::new(RwLock::new(VecDeque::with_capacity(500))),
        protect_events_initialized: Arc::new(AtomicBool::new(false)),
        poe_loads: Arc::new(RwLock::new(Vec::new())),
        tx,
        automation_tx,
        controller_tx,
        adapter_tx,
        pool,
        started: Instant::now(),
        started_at: Utc::now(),
        config: Arc::new(ArcSwap::from_pointee(config)),
        config_path: state_config_path,
        config_write_lock: Arc::new(Mutex::new(())),
        discoveries: Arc::new(RwLock::new(VecDeque::with_capacity(200))),
        bluetooth_status: Arc::new(RwLock::new("disabled".into())),
        mqtt_status: Arc::new(RwLock::new("disabled".into())),
        unifi_status: Arc::new(RwLock::new("disabled".into())),
        protect_status: Arc::new(RwLock::new("disabled".into())),
        generic_camera_status: Arc::new(RwLock::new("disabled".into())),
        rest_status: Arc::new(RwLock::new("disabled".into())),
        nut_status: Arc::new(RwLock::new("disabled".into())),
        moon_status: Arc::new(RwLock::new("disabled".into())),
        protect_management_access: Arc::new(RwLock::new(ProtectManagementAccess::Unknown)),
        jellyfin_status: Arc::new(RwLock::new("disabled".into())),
        weather_status: Arc::new(RwLock::new("disabled".into())),
        ping_status: Arc::new(RwLock::new("disabled".into())),
        wake_on_lan_status: Arc::new(RwLock::new("disabled".into())),
        system_monitor_status: Arc::new(RwLock::new("disabled".into())),
        local_sensors_status: Arc::new(RwLock::new("disabled".into())),
        service_monitor_status: Arc::new(RwLock::new("disabled".into())),
        weather_forecast: Arc::new(RwLock::new(None)),
        media: Arc::new(RwLock::new(MediaOverview {
            status: "disabled".into(),
            server_name: None,
            version: None,
            sessions: vec![],
            updated_at: Utc::now(),
        })),
        media_library: Arc::new(RwLock::new(Vec::new())),
        jellyfin_initialized: Arc::new(AtomicBool::new(false)),
        scene_restore_points: Arc::new(RwLock::new(snapshot.scene_restore_points)),
        unifi_session: Arc::new(Mutex::new(None)),
        network: Arc::new(RwLock::new(NetworkOverview {
            generated_at: Utc::now(),
            status: "starting".into(),
            devices: vec![],
            clients: vec![],
            total_poe_power_w: 0.0,
            download_bps: 0.0,
            upload_bps: 0.0,
        })),
        mqtt_client: Arc::new(RwLock::new(None)),
        mqtt_discovery: Arc::new(RwLock::new(HashMap::new())),
        bthome_counters: Arc::new(RwLock::new(HashMap::new())),
        bluetooth_gatt_commands: Arc::new(RwLock::new(HashMap::new())),
        sessions: Arc::new(RwLock::new(HashMap::new())),
        login_failures: Arc::new(RwLock::new(HashMap::new())),
        automation_trigger_memory: Arc::new(Mutex::new(HashMap::new())),
        automation_run_tokens: Arc::new(Mutex::new(HashMap::new())),
        automation_run_locks: Arc::new(Mutex::new(HashMap::new())),
        pending_automations: Arc::new(RwLock::new(snapshot.pending_automations)),
        zigbee,
        matter,
        homekit,
        zwave,
    };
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
