mod config;
mod domain;
mod helpers;
mod homekit;
mod integration_recipes;
pub mod integrations;
mod matter;
mod seed;
mod storage;
mod zigbee;
mod zwave;
use arc_swap::ArcSwap;
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{
        Path, Query, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use btleplug::{
    api::{
        Central, CentralEvent, CharPropFlags, Characteristic, Manager as _, Peripheral as _,
        ScanFilter, WriteType,
    },
    platform::Manager,
};
use chrono::{DateTime, Datelike, Duration, NaiveTime, Timelike, Utc};
use config::Config;
use domain::*;
use futures::{SinkExt, StreamExt, future::BoxFuture};
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use sunrise::{Coordinates, SolarDay, SolarEvent};
use tokio::sync::{Mutex, RwLock, broadcast, mpsc};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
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

struct ControllerCommand {
    device_id: Uuid,
    capability_id: Uuid,
    value: bool,
}
#[derive(Clone)]
struct AuthSession {
    username: String,
    expires_at: chrono::DateTime<Utc>,
}
#[derive(Clone)]
struct UnifiSession {
    config: config::UnifiConfig,
    client: reqwest::Client,
    base: String,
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
#[derive(Clone)]
struct StateTransition {
    capability_id: Uuid,
    previous: CapabilityValue,
    current: CapabilityValue,
}

#[derive(Clone, Default)]
struct AutomationTriggerMemory {
    initialized: bool,
    armed: bool,
    pending_token: Option<Uuid>,
}

struct AutomationRunCompletion {
    id: Uuid,
    trigger: String,
    started_at: chrono::DateTime<Utc>,
    actions_executed: usize,
    errors: Vec<String>,
    status_override: Option<&'static str>,
}
#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
struct HistoryPoint {
    capability_id: Uuid,
    timestamp: chrono::DateTime<Utc>,
    value: f64,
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

#[derive(Clone)]
struct PoeEnergyLoad {
    id: Uuid,
    address: String,
    name: String,
    power_w: f64,
    room_id: Uuid,
    room_name: String,
}
#[derive(Deserialize)]
struct HistoryQuery {
    capability_id: Option<Uuid>,
    range: Option<String>,
}
#[derive(Deserialize)]
struct Command {
    value: CapabilityValue,
}
#[derive(Deserialize)]
struct ModeCommand {
    mode: HouseholdMode,
    duration_minutes: Option<i64>,
}
#[derive(Deserialize)]
struct AutomationInput {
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
struct ClaimDeviceInput {
    address: String,
    room_id: Uuid,
    name: Option<String>,
}

#[derive(Deserialize)]
struct UpdateDeviceInput {
    name: String,
    room_id: Uuid,
}

#[derive(Deserialize)]
struct AreaInput {
    name: String,
}

#[derive(Deserialize)]
struct RoomInput {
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
struct LoginInput {
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
struct BackupBundle {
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
    if std::env::args().any(|argument| argument == "--hash-password") {
        let password = rpassword::prompt_password("Password: ")?;
        anyhow::ensure!(!password.is_empty(), "password cannot be empty");
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        println!("{hash}");
        return Ok(());
    }
    let (config, config_path) = Config::load()?;
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(&config.logging.filter))
        .init();
    if let Some(path) = &config_path {
        tracing::info!(path = %path.display(), "configuration loaded");
    } else {
        tracing::warn!("haven.toml not found; using safe defaults");
    }
    let pool = match config.database.url.as_deref() {
        Some(url) => match PgPoolOptions::new()
            .max_connections(8)
            .acquire_timeout(std::time::Duration::from_secs(3))
            .connect(url)
            .await
        {
            Ok(p) => {
                sqlx::migrate!("./migrations").run(&p).await?;
                Some(p)
            }
            Err(e) => {
                tracing::warn!(%e,"database unavailable; running in resilient memory mode");
                None
            }
        },
        None => None,
    };
    let seeded = seed::initial();
    let snapshot = if let Some(database) = &pool {
        storage::load(database)
            .await?
            .unwrap_or(storage::PlatformSnapshot {
                home: seeded.0,
                scenes: seeded.1,
                automations: seeded.2,
                runs: VecDeque::new(),
                notifications: VecDeque::new(),
                activity: VecDeque::new(),
                context: None,
                calendar: vec![],
                todos: vec![],
                scene_restore_points: HashMap::new(),
                certifications: VecDeque::new(),
                pending_automations: VecDeque::new(),
            })
    } else {
        storage::PlatformSnapshot {
            home: seeded.0,
            scenes: seeded.1,
            automations: seeded.2,
            runs: VecDeque::new(),
            notifications: VecDeque::new(),
            activity: VecDeque::new(),
            context: None,
            calendar: vec![],
            todos: vec![],
            scene_restore_points: HashMap::new(),
            certifications: VecDeque::new(),
            pending_automations: VecDeque::new(),
        }
    };
    let initial_activity = if snapshot.activity.is_empty() {
        VecDeque::from([ActivityEntry {
            id: Uuid::new_v4(),
            kind: "system".into(),
            title: "Haven is looking after your home".into(),
            reason: "Automation monitoring is active.".into(),
            outcome: "Monitoring your connected and virtual devices".into(),
            created_at: Utc::now(),
        }])
    } else {
        snapshot.activity
    };
    let initial_away_period = quiet_period_label(config.household.away_grace_seconds);
    let initial_context = snapshot.context.unwrap_or(HouseholdContext {
        mode: HouseholdMode::Home,
        occupied_rooms: vec![],
        people: vec![],
        evidence: "Presence sensors are warming up.".into(),
        next_action: format!("Haven will switch to Away after {initial_away_period} of quiet."),
        since: Utc::now(),
        manual_until: None,
    });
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
    tokio::spawn(virtual_device_engine(state.clone()));
    tokio::spawn(helper_clock_engine(state.clone()));
    tokio::spawn(automation_engine(state.clone(), automation_rx));
    tokio::spawn(controller_command_engine(state.clone(), controller_rx));
    if let Some(path) = config_path {
        tokio::spawn(config_watcher(state.clone(), path));
    }
    tokio::spawn(checkpoint_platform(state.clone()));
    tokio::spawn(context_engine(state.clone()));
    tokio::spawn(schedule_engine(state.clone()));
    tokio::spawn(bluetooth_scanner(state.clone()));
    tokio::spawn(bluetooth_gatt_supervisor(state.clone()));
    tokio::spawn(zigbee::supervise(
        state.zigbee.clone(),
        state.config.clone(),
        state.discoveries.clone(),
        zigbee_observation_tx,
    ));
    tokio::spawn(matter::supervise(
        state.matter.clone(),
        state.config.clone(),
    ));
    tokio::spawn(homekit::supervise(
        state.homekit.clone(),
        state.config.clone(),
    ));
    tokio::spawn(zwave::supervise(state.zwave.clone(), state.config.clone()));
    tokio::spawn(zigbee_observation_engine(
        state.clone(),
        zigbee_observation_rx,
    ));
    tokio::spawn(matter_observation_engine(
        state.clone(),
        matter_observation_rx,
    ));
    tokio::spawn(homekit_observation_engine(
        state.clone(),
        homekit_observation_rx,
    ));
    tokio::spawn(zwave_observation_engine(
        state.clone(),
        zwave_observation_rx,
    ));
    tokio::spawn(mqtt_adapter(state.clone()));
    tokio::spawn(unifi_adapter(state.clone()));
    tokio::spawn(generic_camera_adapter(state.clone()));
    tokio::spawn(rest_adapter(state.clone()));
    tokio::spawn(nut_adapter(state.clone()));
    tokio::spawn(moon_adapter(state.clone()));
    tokio::spawn(jellyfin_adapter(state.clone()));
    tokio::spawn(open_meteo_adapter(state.clone()));
    tokio::spawn(ping_adapter(state.clone()));
    tokio::spawn(wake_on_lan_adapter(state.clone()));
    tokio::spawn(system_monitor_adapter(state.clone()));
    tokio::spawn(local_sensors_adapter(state.clone()));
    tokio::spawn(service_monitor_adapter(state.clone()));
    tokio::spawn(availability_monitor(state.clone()));
    tokio::spawn(resume_pending_automations(state.clone()));
    let protected = Router::new()
        .route("/api/home", get(home))
        .route("/api/energy", get(energy))
        .route("/api/network", get(network))
        .route("/api/cameras", get(cameras))
        .route(
            "/api/integrations/unifi-protect/diagnostics",
            get(protect_diagnostics),
        )
        .route("/api/cameras/{id}/snapshot", get(camera_snapshot))
        .route("/api/cameras/{id}/recording", put(update_camera_recording))
        .route("/api/camera-events", get(camera_events))
        .route(
            "/api/camera-events/{id}/thumbnail",
            get(camera_event_thumbnail),
        )
        .route("/api/camera-events/{id}/clip", get(camera_event_clip))
        .route("/api/media", get(media))
        .route("/api/media/library", get(media_library))
        .route(
            "/api/media/sessions/{id}/command",
            post(media_session_command),
        )
        .route("/api/media/items/{id}/image", get(media_item_image))
        .route(
            "/api/automations/presets/media/readiness",
            get(media_automation_readiness),
        )
        .route(
            "/api/automations/presets/media",
            post(create_media_automation_preset),
        )
        .route("/api/areas", get(areas).post(create_area))
        .route("/api/areas/{id}", put(update_area).delete(delete_area))
        .route("/api/rooms", get(rooms))
        .route("/api/rooms/{id}", get(room).put(update_room))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", get(device))
        .route("/api/devices/{id}/details", get(device_detail))
        .route(
            "/api/devices/{id}/certification",
            get(device_certification).post(run_device_certification),
        )
        .route("/api/certifications", get(device_certifications))
        .route(
            "/api/devices/{id}/firmware",
            get(zigbee_ota_status)
                .post(start_zigbee_ota)
                .delete(cancel_zigbee_ota),
        )
        .route(
            "/api/devices/{id}/automation-suggestions",
            get(device_automation_suggestions),
        )
        .route(
            "/api/devices/{id}/automation-suggestions/{key}",
            post(install_device_automation_suggestion),
        )
        .route("/api/devices/{id}", put(update_device))
        .route("/api/devices/{id}/capabilities/{capability}", post(command))
        .route(
            "/api/virtual-devices/templates",
            get(virtual_device_templates),
        )
        .route("/api/virtual-devices", post(create_virtual_device))
        .route(
            "/api/virtual-devices/{id}",
            axum::routing::delete(delete_virtual_device),
        )
        .route("/api/history", get(history))
        .route("/api/scenes", get(scenes).post(create_scene))
        .route("/api/scenes/{id}", put(update_scene).delete(delete_scene))
        .route("/api/scenes/{id}/activate", post(activate_scene))
        .route("/api/automations", get(automations).post(create_automation))
        .route("/api/automation-packs", get(automation_packs))
        .route(
            "/api/automation-packs/{id}/install",
            post(install_automation_pack),
        )
        .route(
            "/api/automations/{id}",
            put(update_automation).delete(delete_automation),
        )
        .route("/api/automations/{id}/run", post(run_automation))
        .route("/api/automations/{id}/runs", get(automation_runs))
        .route("/api/notifications", get(notifications))
        .route("/api/notifications/test", post(test_notification_delivery))
        .route(
            "/api/notifications/delivery",
            get(notification_delivery_settings).put(update_notification_delivery_settings),
        )
        .route("/api/activity", get(activity))
        .route("/api/context", get(context))
        .route("/api/context/mode", post(set_mode))
        .route("/api/calendar", get(calendar).post(create_calendar_event))
        .route(
            "/api/calendar/{id}",
            put(update_calendar_event).delete(delete_calendar_event),
        )
        .route("/api/todos", get(todos).post(create_todo))
        .route("/api/todos/{id}", put(update_todo).delete(delete_todo))
        .route("/api/conversation", post(conversation))
        .route("/api/weather", get(weather))
        .route("/api/schedules", get(schedules))
        .route("/api/integrations/discovered", get(discovered_devices))
        .route(
            "/api/integrations/controllers",
            get(integration_controllers),
        )
        .route(
            "/api/integrations/settings",
            get(integration_settings).put(update_integration_settings),
        )
        .route(
            "/api/integrations/matter/commissioning",
            get(matter_commissioning_status).post(commission_matter_device),
        )
        .route(
            "/api/integrations/homekit",
            get(homekit_status).post(discover_homekit),
        )
        .route("/api/integrations/homekit/pair", post(pair_homekit))
        .route(
            "/api/integrations/zwave",
            get(zwave_status).post(zwave_operation),
        )
        .route(
            "/api/integrations/zwave/backup",
            get(zwave_backup_status)
                .post(create_zwave_backup)
                .put(restore_zwave_backup),
        )
        .route(
            "/api/integrations/zwave/backup/export",
            get(export_zwave_backup),
        )
        .route(
            "/api/integrations/zigbee/commissioning",
            get(zigbee_commissioning_status)
                .post(start_zigbee_commissioning)
                .delete(stop_zigbee_commissioning),
        )
        .route(
            "/api/integrations/zigbee/diagnostics",
            get(zigbee_diagnostics),
        )
        .route(
            "/api/integrations/zigbee/network",
            post(create_zigbee_network),
        )
        .route(
            "/api/integrations/zigbee/backup",
            get(zigbee_backup_status).post(restore_zigbee_network),
        )
        .route(
            "/api/integrations/zigbee/backup/export",
            get(export_zigbee_backup),
        )
        .route(
            "/api/integrations/discovered/claim",
            post(claim_discovered_device),
        )
        .route("/api/notifications/{id}/read", put(read_notification))
        .route("/api/realtime", get(realtime))
        .route("/api/backups/export", get(export_backup))
        .route("/api/backups/restore", post(restore_backup))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            authorize_request,
        ));
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/status", get(auth_status))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/integrations/events", post(adapter_event))
        .route(
            "/api/integrations/recipes/{id}/events",
            post(recipe_webhook),
        )
        .route("/api/integrations/commands", get(adapter_commands))
        .merge(protected)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());
    let bind = state.config.load().server.bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind,"Haven backend ready");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn adapter_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(event): Json<integrations::AdapterEvent>,
) -> Result<StatusCode, StatusCode> {
    let config = s.config.load();
    if !config.adapters.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let supplied = headers
        .get("x-haven-adapter-token")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !config.adapters.tokens.iter().any(|token| token == supplied) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !event.validate() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = format!("{}:{}", event.adapter.trim(), event.address.trim());
    let name = event.name.trim().to_string();
    let protocol = event.protocol.trim().to_string();
    let rssi = event.rssi;
    let observations = event.into_observations();
    drop(config);
    ingest_observations(&s, &address, &name, &protocol, rssi, observations).await;
    Ok(StatusCode::ACCEPTED)
}

async fn recipe_webhook(
    State(s): State<AppState>,
    Path(id): Path<String>,
    request: Request,
) -> Result<StatusCode, StatusCode> {
    let config = s.config.load_full();
    if !config.services.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let target = config
        .services
        .recipe_targets
        .iter()
        .find(|target| target.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let supplied = request
        .headers()
        .get("x-haven-webhook-secret")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !constant_time_secret_eq(supplied, &target.webhook_secret) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let bytes = to_bytes(
        request.into_body(),
        integrations::recipe_monitor::MAX_RESPONSE_BYTES,
    )
    .await
    .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let payload: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
    let sample = integrations::recipe_monitor::webhook(&target, &payload)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    ingest_observations_with_metadata(
        &s,
        &format!("service:{}:{}", sample.protocol, target.id),
        &target.name,
        &sample.protocol,
        None,
        Some(sample.manufacturer),
        Some(sample.model),
        sample.observations,
    )
    .await;
    Ok(StatusCode::ACCEPTED)
}

fn constant_time_secret_eq(supplied: &str, expected: &str) -> bool {
    use sha2::{Digest, Sha256};
    let supplied = Sha256::digest(supplied.as_bytes());
    let expected = Sha256::digest(expected.as_bytes());
    supplied
        .iter()
        .zip(expected.iter())
        .fold(0_u8, |difference, (left, right)| {
            difference | (left ^ right)
        })
        == 0
}

async fn adapter_commands(
    State(s): State<AppState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, StatusCode> {
    let supplied = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let config = s.config.load();
    if !config.adapters.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    if !config.adapters.tokens.iter().any(|token| token == supplied) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let receiver = s.adapter_tx.subscribe();
    Ok(ws.on_upgrade(move |socket| adapter_command_socket(socket, receiver)))
}

async fn adapter_command_socket(
    socket: WebSocket,
    mut receiver: broadcast::Receiver<integrations::AdapterCommand>,
) {
    let (mut output, mut input) = socket.split();
    loop {
        tokio::select! {
            command = receiver.recv() => match command {
                Ok(command) => {
                    let Ok(text) = serde_json::to_string(&command) else { continue };
                    if output.send(Message::Text(text.into())).await.is_err() { break; }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            },
            message = input.next() => if message.is_none() { break },
        }
    }
}

async fn auth_status(State(state): State<AppState>, request: Request) -> Json<AuthStatus> {
    let enabled = state.config.load().auth.enabled;
    let user = authenticated_user(&state, session_token(&request).map(str::to_owned)).await;
    Json(AuthStatus {
        enabled,
        authenticated: !enabled || user.is_some(),
        user,
    })
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<Response, StatusCode> {
    let config = state.config.load_full();
    if !config.auth.enabled {
        return Ok(Json(AuthStatus {
            enabled: false,
            authenticated: true,
            user: None,
        })
        .into_response());
    }
    let username_key = input.username.trim().to_lowercase();
    let now = Utc::now();
    {
        let mut failures = state.login_failures.write().await;
        let attempts = failures.entry(username_key.clone()).or_default();
        trim_login_failures(attempts, now, config.auth.lockout_seconds);
        if attempts.len() >= config.auth.max_attempts {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
    }
    let configured_user = config
        .auth
        .users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&username_key))
        .cloned();
    // Unknown users verify against a real configured hash too, keeping failure
    // timing close enough that account names are not disclosed over the LAN.
    let hash = configured_user
        .as_ref()
        .map(|user| user.password_hash.clone())
        .or_else(|| {
            config
                .auth
                .users
                .first()
                .map(|user| user.password_hash.clone())
        })
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let password = input.password;
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).ok().is_some_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let Some(configured_user) = configured_user.filter(|_| valid) else {
        state
            .login_failures
            .write()
            .await
            .entry(username_key)
            .or_default()
            .push_back(now);
        return Err(StatusCode::UNAUTHORIZED);
    };
    state.login_failures.write().await.remove(&username_key);

    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let max_age = config.auth.session_hours * 60 * 60;
    {
        let mut sessions = state.sessions.write().await;
        sessions.retain(|_, session| session.expires_at > now);
        sessions.insert(
            token.clone(),
            AuthSession {
                username: configured_user.username.clone(),
                expires_at: now + Duration::hours(config.auth.session_hours),
            },
        );
    }
    let user = AuthenticatedUser {
        username: configured_user.username,
        name: configured_user.name,
        role: configured_user.role,
    };
    let cookie =
        format!("haven_session={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}");
    let mut response = Json(AuthStatus {
        enabled: true,
        authenticated: true,
        user: Some(user),
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    Ok(response)
}

async fn logout(State(state): State<AppState>, request: Request) -> Response {
    if let Some(token) = session_token(&request).map(str::to_owned) {
        state.sessions.write().await.remove(&token);
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("haven_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0"),
    );
    response
}

async fn authorize_request(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if !state.config.load().auth.enabled {
        return next.run(request).await;
    }
    let token = session_token(&request).map(str::to_owned);
    let Some(user) = authenticated_user(&state, token).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if !role_allows(&user.role, request.method(), request.uri().path()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

fn role_allows(role: &UserRole, method: &Method, path: &str) -> bool {
    match role {
        UserRole::Owner => true,
        UserRole::Member => {
            method != Method::DELETE
                && path != "/api/backups/restore"
                && path != "/api/integrations/settings"
                && path != "/api/notifications/delivery"
                && path != "/api/integrations/zigbee/network"
                && path != "/api/integrations/zigbee/backup/export"
                && !(method == Method::POST && path == "/api/integrations/matter/commissioning")
                && !(method == Method::POST && path == "/api/integrations/zigbee/backup")
                && !(method != Method::GET && path.starts_with("/api/integrations/zwave"))
                && path != "/api/integrations/zwave/backup/export"
                && !(method == Method::POST && path.ends_with("/firmware"))
                && !path.ends_with("/recording")
        }
        UserRole::Viewer => {
            matches!(method, &Method::GET | &Method::HEAD | &Method::OPTIONS)
                && path != "/api/integrations/zwave/backup/export"
        }
    }
}

async fn export_backup(State(state): State<AppState>) -> Response {
    let history = if let Some(pool) = &state.pool {
        match sqlx::query_as::<_, HistoryPoint>(
            "SELECT capability_id,timestamp,value FROM sensor_history ORDER BY timestamp",
        )
        .fetch_all(pool)
        .await
        {
            Ok(history) => history,
            Err(error) => {
                tracing::warn!(%error, "could not export persisted history; using memory buffer");
                state.history.read().await.iter().cloned().collect()
            }
        }
    } else {
        state.history.read().await.iter().cloned().collect()
    };
    let bundle = BackupBundle {
        format: "haven-backup".into(),
        version: 1,
        created_at: Utc::now(),
        snapshot: platform_snapshot(&state).await,
        history,
    };
    let mut response = Json(bundle).into_response();
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=haven-backup.json"),
    );
    response
}

async fn restore_backup(
    State(state): State<AppState>,
    Json(bundle): Json<BackupBundle>,
) -> Result<Json<BackupSummary>, StatusCode> {
    validate_backup(&bundle)?;
    if let Some(pool) = &state.pool {
        storage::save(pool, &bundle.snapshot)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "backup restore persistence failed");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        let mut transaction = pool.begin().await.map_err(|error| {
            tracing::warn!(%error, "backup history restore transaction failed");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
        sqlx::query("DELETE FROM sensor_history")
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "could not clear history during restore");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        for point in &bundle.history {
            sqlx::query(
                "INSERT INTO sensor_history (capability_id,timestamp,value) VALUES ($1,$2,$3)",
            )
            .bind(point.capability_id)
            .bind(point.timestamp)
            .bind(point.value)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "could not restore history point");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        }
        transaction.commit().await.map_err(|error| {
            tracing::warn!(%error, "could not commit restored history");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    }
    let snapshot = bundle.snapshot;
    let summary = BackupSummary {
        restored_at: Utc::now(),
        rooms: snapshot.home.rooms.len(),
        devices: snapshot
            .home
            .rooms
            .iter()
            .map(|room| room.devices.len())
            .sum(),
        automations: snapshot.automations.len(),
        scenes: snapshot.scenes.len(),
        history_points: bundle.history.len(),
    };
    *state.home.write().await = snapshot.home;
    *state.scenes.write().await = snapshot.scenes;
    *state.automations.write().await = snapshot.automations;
    *state.runs.write().await = snapshot.runs;
    *state.notifications.write().await = snapshot.notifications;
    *state.activity.write().await = snapshot.activity;
    *state.calendar.write().await = snapshot.calendar;
    *state.todos.write().await = snapshot.todos;
    *state.scene_restore_points.write().await = snapshot.scene_restore_points;
    *state.certifications.write().await = snapshot.certifications;
    *state.pending_automations.write().await = snapshot.pending_automations;
    *state.history.write().await = bundle.history.into_iter().collect();
    if let Some(context) = snapshot.context {
        *state.context.write().await = context;
    }
    let _ = state.tx.send(RealtimeEvent::PlatformRestored {
        timestamp: summary.restored_at,
    });
    Ok(Json(summary))
}

async fn platform_snapshot(state: &AppState) -> storage::PlatformSnapshot {
    storage::PlatformSnapshot {
        home: state.home.read().await.clone(),
        scenes: state.scenes.read().await.clone(),
        automations: state.automations.read().await.clone(),
        runs: state.runs.read().await.clone(),
        notifications: state.notifications.read().await.clone(),
        activity: state.activity.read().await.clone(),
        context: Some(state.context.read().await.clone()),
        calendar: state.calendar.read().await.clone(),
        todos: state.todos.read().await.clone(),
        scene_restore_points: state.scene_restore_points.read().await.clone(),
        certifications: state.certifications.read().await.clone(),
        pending_automations: state.pending_automations.read().await.clone(),
    }
}

fn validate_backup(bundle: &BackupBundle) -> Result<(), StatusCode> {
    if bundle.format != "haven-backup" || bundle.version != 1 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if bundle.snapshot.home.name.trim().is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut room_ids = HashSet::new();
    let mut device_ids = HashSet::new();
    let mut capability_ids = HashSet::new();
    let mut capability_index = HashMap::new();
    for room in &bundle.snapshot.home.rooms {
        if !room_ids.insert(room.id) || room.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for device in &room.devices {
            if device.room_id != room.id
                || !device_ids.insert(device.id)
                || device.name.trim().is_empty()
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            for capability in &device.capabilities {
                if !capability_ids.insert(capability.id) || !capability.accepts(&capability.value) {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                capability_index.insert(capability.id, (device.id, capability));
            }
        }
    }
    if bundle
        .history
        .iter()
        .any(|point| !point.value.is_finite() || !capability_ids.contains(&point.capability_id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut certification_ids = HashSet::new();
    if bundle.snapshot.certifications.iter().any(|certification| {
        !certification_ids.insert(certification.id)
            || !device_ids.contains(&certification.device_id)
            || certification.checks.is_empty()
    }) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut scene_ids = HashSet::new();
    for scene in &bundle.snapshot.scenes {
        if !scene_ids.insert(scene.id) || scene.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for action in &scene.actions {
            let Some((device_id, capability)) = capability_index.get(&action.capability_id) else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if *device_id != action.device_id
                || !capability.writable
                || !capability.accepts(&action.value)
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
    }
    for (restore_key, actions) in &bundle.snapshot.scene_restore_points {
        if !valid_restore_key(restore_key) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for action in actions {
            let Some((device_id, capability)) = capability_index.get(&action.capability_id) else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if *device_id != action.device_id
                || !capability.writable
                || !capability.accepts(&action.value)
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
    }
    let mut automation_ids = HashSet::new();
    for automation in &bundle.snapshot.automations {
        if !automation_ids.insert(automation.id) || automation.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let trigger_valid = match &automation.trigger {
            AutomationTrigger::CapabilityChanged { capability_id } => {
                capability_index.contains_key(capability_id)
            }
            AutomationTrigger::NumericAbove {
                capability_id,
                value,
            }
            | AutomationTrigger::NumericBelow {
                capability_id,
                value,
            } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| {
                    capability.value.number().is_some() && value.is_finite()
                }),
            AutomationTrigger::BooleanBecameTrue { capability_id }
            | AutomationTrigger::BooleanBecameFalse { capability_id } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| capability.value.boolean().is_some()),
            AutomationTrigger::EventReceived {
                capability_id,
                value,
            } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| {
                    matches!(
                        capability.kind,
                        CapabilityKind::ButtonEvent | CapabilityKind::DimmerEvent
                    ) && value.as_ref().is_none_or(|value| !value.trim().is_empty())
                }),
            AutomationTrigger::Time { time, .. } => {
                if NaiveTime::parse_from_str(time, "%H:%M").is_err() {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                true
            }
            AutomationTrigger::HouseholdModeChanged { .. } => true,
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
            AutomationTrigger::Manual => true,
        };
        if !trigger_valid {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for condition in &automation.conditions {
            match condition {
                AutomationCondition::Comparison {
                    capability_id,
                    value,
                    ..
                } if capability_index
                    .get(capability_id)
                    .is_none_or(|(_, capability)| !capability.accepts(value)) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::CapabilityComparison {
                    left_capability_id,
                    right_capability_id,
                    margin,
                    ..
                } if !margin.is_finite()
                    || *margin < 0.0
                    || [left_capability_id, right_capability_id].iter().any(|id| {
                        capability_index
                            .get(id)
                            .is_none_or(|(_, capability)| capability.value.number().is_none())
                    }) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::RoomOccupancy { room_id, .. }
                    if !room_ids.contains(room_id) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::TimeRange { start, end }
                    if NaiveTime::parse_from_str(start, "%H:%M").is_err()
                        || NaiveTime::parse_from_str(end, "%H:%M").is_err() =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::SunBelowHorizon { offset_minutes }
                    if !(-180..=180).contains(offset_minutes) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                _ => {}
            }
        }
        for action in &automation.actions {
            match action {
                AutomationAction::SetCapability {
                    device_id,
                    capability_id,
                    value,
                } => {
                    let Some((expected_device, capability)) = capability_index.get(capability_id)
                    else {
                        return Err(StatusCode::UNPROCESSABLE_ENTITY);
                    };
                    if expected_device != device_id
                        || !capability.writable
                        || !capability.accepts(value)
                    {
                        return Err(StatusCode::UNPROCESSABLE_ENTITY);
                    }
                }
                AutomationAction::ActivateScene { scene_id }
                | AutomationAction::ActivateSceneWithRestore { scene_id, .. }
                    if !scene_ids.contains(scene_id) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::ActivateSceneWithRestore { restore_key, .. }
                | AutomationAction::RestoreScene { restore_key }
                    if !valid_restore_key(restore_key) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::ControlMedia { device_name, .. }
                    if device_name
                        .as_ref()
                        .is_some_and(|name| name.trim().is_empty()) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::CreateNotification { message }
                | AutomationAction::LogEvent { message }
                    if message.trim().is_empty() =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                _ => {}
            }
        }
    }
    if bundle
        .snapshot
        .runs
        .iter()
        .any(|run| !automation_ids.contains(&run.automation_id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

fn trim_login_failures(
    failures: &mut VecDeque<chrono::DateTime<Utc>>,
    now: chrono::DateTime<Utc>,
    lockout_seconds: i64,
) {
    let cutoff = now - Duration::seconds(lockout_seconds);
    while failures.front().is_some_and(|failure| *failure <= cutoff) {
        failures.pop_front();
    }
}

async fn authenticated_user(state: &AppState, token: Option<String>) -> Option<AuthenticatedUser> {
    let token = token?;
    let session = state.sessions.read().await.get(&token).cloned()?;
    if session.expires_at <= Utc::now() {
        state.sessions.write().await.remove(&token);
        return None;
    }
    state
        .config
        .load()
        .auth
        .users
        .iter()
        .find(|user| user.username == session.username)
        .map(|user| AuthenticatedUser {
            username: user.username.clone(),
            name: user.name.clone(),
            role: user.role.clone(),
        })
}

fn session_token(request: &Request) -> Option<&str> {
    request
        .headers()
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|cookie| cookie.strip_prefix("haven_session="))
        .filter(|token| !token.is_empty())
}

async fn health(State(s): State<AppState>) -> Json<serde_json::Value> {
    let config = s.config.load();
    let bluetooth = s.bluetooth_status.read().await.clone();
    let mqtt = s.mqtt_status.read().await.clone();
    let unifi = s.unifi_status.read().await.clone();
    let protect = s.protect_status.read().await.clone();
    let generic_camera = s.generic_camera_status.read().await.clone();
    let rest = s.rest_status.read().await.clone();
    let nut = s.nut_status.read().await.clone();
    let moon = s.moon_status.read().await.clone();
    let jellyfin = s.jellyfin_status.read().await.clone();
    let weather = s.weather_status.read().await.clone();
    let ping = s.ping_status.read().await.clone();
    let wake_on_lan = s.wake_on_lan_status.read().await.clone();
    let system_monitor = s.system_monitor_status.read().await.clone();
    let local_sensors = s.local_sensors_status.read().await.clone();
    let services = s.service_monitor_status.read().await.clone();
    let zigbee = s.zigbee.integration_status().await;
    let matter = s.matter.status().await;
    let homekit = s.homekit.status().await;
    let zwave = s.zwave.status().await;
    Json(
        serde_json::json!({"status":"ok","database":if s.pool.is_some(){"connected"}else{"degraded"},"uptime_seconds":s.started.elapsed().as_secs(),"integrations":{"mqtt":mqtt,"unifi":unifi,"protect":protect,"generic_camera":generic_camera,"rest":rest,"nut":nut,"moon":moon,"uptime":local_sensor_health(config.local_sensors.enabled && config.local_sensors.uptime, &local_sensors),"local_ip":local_sensor_health(config.local_sensors.enabled && config.local_sensors.local_ip, &local_sensors),"cpuspeed":local_sensor_health(config.local_sensors.enabled && config.local_sensors.cpu_speed, &local_sensors),"season":local_sensor_health(config.local_sensors.enabled && config.local_sensors.season, &local_sensors),"version":local_sensor_health(config.local_sensors.enabled && config.local_sensors.version, &local_sensors),"worldclock":local_sensor_health(config.local_sensors.enabled && !config.local_sensors.worldclocks.is_empty(), &local_sensors),"services":services,"jellyfin":jellyfin,"open_meteo":weather,"ping":ping,"wake_on_lan":wake_on_lan,"system_monitor":system_monitor,"zigbee":zigbee,"matter":serde_json::to_value(matter.state).ok().and_then(|value| value.as_str().map(str::to_owned)).unwrap_or_else(|| "error".into()),"homekit":serde_json::to_value(homekit.state).ok().and_then(|value| value.as_str().map(str::to_owned)).unwrap_or_else(|| "error".into()),"zwave":serde_json::to_value(zwave.state).ok().and_then(|value| value.as_str().map(str::to_owned)).unwrap_or_else(|| "error".into()),"bluetooth":bluetooth,"brrr":if config.notifications.brrr.enabled{"configured"}else{"disabled"}}}),
    )
}

fn local_sensor_health(enabled: bool, status: &str) -> &str {
    if enabled { status } else { "disabled" }
}
async fn config_watcher(state: AppState, path: std::path::PathBuf) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tick.tick().await;
        match Config::load_path(&path) {
            Ok(next) if *state.config.load_full() != next => {
                let previous = state.config.load_full();
                if previous.server != next.server || previous.database != next.database {
                    tracing::warn!(
                        "server.bind and database.url changes require a backend restart"
                    );
                }
                state.config.store(Arc::new(next));
                tracing::info!(path = %path.display(), "configuration hot-reloaded");
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, "configuration reload rejected; keeping last valid settings")
            }
        }
    }
}
async fn checkpoint_platform(state: AppState) {
    let Some(pool) = state.pool.clone() else {
        return;
    };
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(10));
    loop {
        interval.tick().await;
        let snapshot = storage::PlatformSnapshot {
            home: state.home.read().await.clone(),
            scenes: state.scenes.read().await.clone(),
            automations: state.automations.read().await.clone(),
            runs: state.runs.read().await.clone(),
            notifications: state.notifications.read().await.clone(),
            activity: state.activity.read().await.clone(),
            context: Some(state.context.read().await.clone()),
            calendar: state.calendar.read().await.clone(),
            todos: state.todos.read().await.clone(),
            scene_restore_points: state.scene_restore_points.read().await.clone(),
            certifications: state.certifications.read().await.clone(),
            pending_automations: state.pending_automations.read().await.clone(),
        };
        if let Err(error) = storage::save(&pool, &snapshot).await {
            tracing::warn!(%error, "platform checkpoint failed");
        }
    }
}
async fn home(State(s): State<AppState>) -> Json<Home> {
    Json(s.home.read().await.clone())
}

fn capability_number(device: &Device, kind: CapabilityKind) -> Option<(&Capability, f64)> {
    device
        .capabilities
        .iter()
        .find(|capability| capability.kind == kind)
        .and_then(|capability| capability.value.number().map(|value| (capability, value)))
}

fn power_in_watts(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("kW") => value * 1_000.0,
        Some("mW") => value / 1_000.0,
        _ => value,
    }
}

fn energy_in_kwh(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("Wh") => value / 1_000.0,
        Some("MWh") => value * 1_000.0,
        _ => value,
    }
}

#[cfg(test)]
fn build_energy_overview(home: &Home) -> EnergyOverview {
    build_energy_overview_with_poe(home, &[])
}

fn build_energy_overview_with_poe(home: &Home, poe_loads: &[PoeEnergyLoad]) -> EnergyOverview {
    let mut sources = Vec::new();
    let mut devices = Vec::new();
    let mut room_totals = HashMap::<Uuid, (String, f64, f64, bool)>::new();
    let mut solar_generation_w = 0.0;
    let mut grid_power_w = 0.0;
    let mut battery_power_w = 0.0;
    let mut battery_charge_percent = None;
    let mut load_energy_kwh = 0.0;
    let mut load_energy_known = false;
    let mut grid_energy_kwh = 0.0;

    for room in &home.rooms {
        for device in &room.devices {
            let Some((power_capability, raw_power)) =
                capability_number(device, CapabilityKind::Power)
            else {
                continue;
            };
            let power_w = if device.available {
                power_in_watts(power_capability, raw_power)
            } else {
                0.0
            };
            let energy_today_kwh = capability_number(device, CapabilityKind::Energy)
                .map(|(capability, value)| energy_in_kwh(capability, value));
            let role = device.metadata.energy_role.unwrap_or(EnergyRole::Load);

            match role {
                EnergyRole::Load => {
                    if let Some(energy) = energy_today_kwh {
                        load_energy_kwh += energy;
                        load_energy_known = true;
                    }
                    devices.push(EnergyBreakdown {
                        id: device.id,
                        name: device.name.clone(),
                        power_w: power_w.max(0.0),
                        energy_today_kwh,
                        share_percent: 0.0,
                    });
                    let entry = room_totals
                        .entry(room.id)
                        .or_insert_with(|| (room.name.clone(), 0.0, 0.0, false));
                    entry.1 += power_w.max(0.0);
                    if let Some(energy) = energy_today_kwh {
                        entry.2 += energy;
                        entry.3 = true;
                    }
                }
                EnergyRole::Solar => solar_generation_w += power_w.max(0.0),
                EnergyRole::Grid => {
                    grid_power_w += power_w;
                    grid_energy_kwh += energy_today_kwh.unwrap_or(0.0);
                }
                EnergyRole::Battery => {
                    battery_power_w += power_w;
                    battery_charge_percent =
                        capability_number(device, CapabilityKind::Battery).map(|(_, value)| value);
                }
            }

            if role != EnergyRole::Load {
                sources.push(EnergySource {
                    device_id: device.id,
                    capability_id: power_capability.id,
                    name: device.name.clone(),
                    role,
                    power_w,
                    energy_today_kwh,
                    charge_percent: capability_number(device, CapabilityKind::Battery)
                        .map(|(_, value)| value),
                    available: device.available,
                });
            }
        }
    }

    let claimed_addresses = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter_map(|device| device.metadata.address.as_deref())
        .collect::<HashSet<_>>();
    for load in poe_loads
        .iter()
        .filter(|load| !claimed_addresses.contains(load.address.as_str()))
    {
        devices.push(EnergyBreakdown {
            id: load.id,
            name: load.name.clone(),
            power_w: load.power_w.max(0.0),
            energy_today_kwh: None,
            share_percent: 0.0,
        });
        let entry = room_totals
            .entry(load.room_id)
            .or_insert_with(|| (load.room_name.clone(), 0.0, 0.0, false));
        entry.1 += load.power_w.max(0.0);
    }

    let home_consumption_w = devices.iter().map(|device| device.power_w).sum::<f64>();
    let denominator = home_consumption_w.max(1.0);
    for device in &mut devices {
        device.share_percent = device.power_w / denominator * 100.0;
    }
    devices.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));
    let mut rooms = room_totals
        .into_iter()
        .map(
            |(id, (name, power_w, energy, energy_known))| EnergyBreakdown {
                id,
                name,
                power_w,
                energy_today_kwh: energy_known.then_some(energy),
                share_percent: power_w / denominator * 100.0,
            },
        )
        .collect::<Vec<_>>();
    rooms.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));

    EnergyOverview {
        generated_at: Utc::now(),
        home_consumption_w,
        solar_generation_w,
        grid_import_w: grid_power_w.max(0.0),
        grid_export_w: (-grid_power_w).max(0.0),
        battery_power_w,
        battery_charge_percent,
        energy_today_kwh: if load_energy_known {
            load_energy_kwh
        } else {
            grid_energy_kwh
        },
        self_sufficiency_percent: (home_consumption_w > 0.0).then_some(
            ((solar_generation_w + battery_power_w.max(0.0)) / home_consumption_w * 100.0)
                .clamp(0.0, 100.0),
        ),
        sources,
        devices,
        rooms,
    }
}

async fn energy(State(s): State<AppState>) -> Json<EnergyOverview> {
    Json(build_energy_overview_with_poe(
        &*s.home.read().await,
        &s.poe_loads.read().await,
    ))
}
async fn network(State(s): State<AppState>) -> Json<NetworkOverview> {
    Json(s.network.read().await.clone())
}
async fn cameras(State(s): State<AppState>) -> Json<Vec<CameraDevice>> {
    let mut cameras = s.cameras.read().await.clone();
    cameras.extend(s.generic_cameras.read().await.clone());
    let home = s.home.read().await;
    cameras.extend(virtual_cameras(&home));
    Json(cameras)
}

async fn protect_diagnostics(State(state): State<AppState>) -> Json<ProtectDiagnostics> {
    let config = state.config.load().unifi.clone();
    let cameras = state.cameras.read().await;
    let status = state.protect_status.read().await.clone();
    let management_access = state.protect_management_access.read().await.clone();
    let online_camera_count = cameras.iter().filter(|camera| camera.online).count();
    let detail = match (&status[..], &management_access) {
        ("disabled", _) => "UniFi Protect is disabled in the local configuration.",
        ("connected", ProtectManagementAccess::Denied) => {
            "Live view and events work, but the dedicated UniFi account needs Protect camera-management permission before Haven can change recording settings."
        }
        ("connected", ProtectManagementAccess::Allowed) => {
            "Live view, events and camera-management controls are available locally."
        }
        ("connected", ProtectManagementAccess::Unknown) => {
            "Live view and events are available. Management permission will be verified on the first camera setting change."
        }
        _ => "Haven cannot currently reach the local UniFi Protect service.",
    };
    Json(ProtectDiagnostics {
        enabled: config.enabled && config.protect_enabled,
        status: status.clone(),
        camera_count: cameras.len(),
        online_camera_count,
        live_view_available: status == "connected" && online_camera_count > 0,
        event_timeline_available: status == "connected"
            && state.protect_events_initialized.load(Ordering::Acquire),
        management_access,
        detail: detail.into(),
    })
}

fn virtual_cameras(home: &Home) -> Vec<CameraDevice> {
    home.rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| {
            device_is_virtual(device)
                && device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == CapabilityKind::CameraStream)
        })
        .map(|device| {
            let recording_mode = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Enumeration)
                .and_then(|capability| match &capability.value {
                    CapabilityValue::Text(value) => Some(value.as_str()),
                    _ => None,
                });
            CameraDevice {
                id: device.id.to_string(),
                name: device.name.clone(),
                model: device
                    .metadata
                    .model
                    .clone()
                    .unwrap_or_else(|| "Virtual camera".into()),
                integration: "virtual".into(),
                online: device.available,
                recording: recording_mode != Some("never"),
                recording_mode: match recording_mode {
                    Some("always") => CameraRecordingMode::Always,
                    Some("never") => CameraRecordingMode::Never,
                    _ => CameraRecordingMode::Detections,
                },
                motion_detection: device.capabilities.iter().any(|capability| {
                    capability.kind == CapabilityKind::Motion
                        && capability.value.boolean() == Some(true)
                }),
                firmware: Some("virtual-1".into()),
                ip_address: None,
                network_client_id: None,
                connected_to: Some("Haven virtual device engine".into()),
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: true,
                has_package_camera: false,
                has_speaker: true,
                microphone_enabled: true,
                last_seen: device.metadata.last_seen,
                channels: vec![CameraChannel {
                    id: 0,
                    name: "High".into(),
                    width: 1280,
                    height: 720,
                    fps: 15,
                }],
            }
        })
        .collect()
}

async fn update_camera_recording(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<CameraRecordingInput>,
) -> Result<StatusCode, StatusCode> {
    if id.starts_with("generic:") {
        return if s
            .generic_cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == id)
        {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if let Ok(device_id) = Uuid::parse_str(&id) {
        let capabilities = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find(|device| device.id == device_id && device_is_virtual(device))
                .filter(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::CameraStream)
                })
                .map(|device| {
                    device
                        .capabilities
                        .iter()
                        .filter_map(|capability| match capability.kind {
                            CapabilityKind::Enumeration => Some((
                                capability.id,
                                CapabilityValue::Text(
                                    match input.mode {
                                        CameraRecordingMode::Never => "never",
                                        CameraRecordingMode::Detections => "detections",
                                        CameraRecordingMode::Always => "always",
                                    }
                                    .into(),
                                ),
                            )),
                            CapabilityKind::Motion => Some((
                                capability.id,
                                CapabilityValue::Boolean(input.motion_detection),
                            )),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
        };
        if let Some(capabilities) = capabilities {
            for (capability_id, value) in capabilities {
                apply_event(&s, device_id, capability_id, value, "virtual").await?;
            }
            persist_platform_now(&s).await;
            let _ = s.tx.send(RealtimeEvent::CamerasChanged);
            return Ok(StatusCode::NO_CONTENT);
        }
    }
    if !safe_jellyfin_id(&id) || !s.cameras.read().await.iter().any(|camera| camera.id == id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let config = s.config.load().unifi.clone();
    if !config.enabled || !config.protect_enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let (client, base) = shared_authenticated_unifi_client(&s, &config)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let mode = match input.mode {
        CameraRecordingMode::Never => "never",
        CameraRecordingMode::Detections => "detections",
        CameraRecordingMode::Always => "always",
    };
    let response = client
        .patch(format!("{base}/proxy/protect/api/cameras/{id}"))
        .json(&serde_json::json!({
            "recordingSettings": {
                "mode": mode,
                "enableMotionDetection": input.motion_detection
            }
        }))
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *s.unifi_session.lock().await = None;
            *s.protect_management_access.write().await = ProtectManagementAccess::Denied;
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::warn!(status = %response.status(), camera_id = %id, "Protect rejected camera recording settings");
        return Err(StatusCode::BAD_GATEWAY);
    }
    *s.protect_management_access.write().await = ProtectManagementAccess::Allowed;
    if let Some(camera) = s
        .cameras
        .write()
        .await
        .iter_mut()
        .find(|camera| camera.id == id)
    {
        camera.recording_mode = input.mode;
        camera.motion_detection = input.motion_detection;
    }
    let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    record_activity(
        &s,
        "camera",
        "Camera recording settings changed".into(),
        "An owner updated a local Protect camera.".into(),
        format!("Recording mode is now {mode}."),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct CameraEventsQuery {
    camera_id: Option<String>,
    limit: Option<usize>,
}

async fn camera_events(
    State(s): State<AppState>,
    Query(query): Query<CameraEventsQuery>,
) -> Json<Vec<CameraEvent>> {
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    Json(
        s.camera_events
            .read()
            .await
            .iter()
            .rev()
            .filter(|event| {
                query
                    .camera_id
                    .as_deref()
                    .is_none_or(|camera_id| event.camera_id.as_deref() == Some(camera_id))
            })
            .take(limit)
            .cloned()
            .collect(),
    )
}

async fn camera_event_thumbnail(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CameraSnapshotQuery>,
) -> Result<Response, StatusCode> {
    let event = s
        .camera_events
        .read()
        .await
        .iter()
        .find(|event| event.id == id && event.has_thumbnail)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let width = query.width.unwrap_or(640).clamp(320, 1920);
    let height = query.height.unwrap_or(360).clamp(180, 1080);
    proxy_protect_media(
        &s,
        format!(
            "/proxy/protect/api/thumbnails/e-{}?w={width}&h={height}",
            event.id
        ),
        "image/jpeg",
    )
    .await
}

async fn camera_event_clip(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let event = s
        .camera_events
        .read()
        .await
        .iter()
        .find(|event| event.id == id && event.has_clip)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let camera_id = event.camera_id.ok_or(StatusCode::NOT_FOUND)?;
    let end = event.ended_at.ok_or(StatusCode::NOT_FOUND)?;
    proxy_protect_media(
        &s,
        format!(
            "/proxy/protect/api/video/export?camera={camera_id}&start={}&end={}&channel=0",
            event.started_at.timestamp_millis(),
            end.timestamp_millis()
        ),
        "video/mp4",
    )
    .await
}

async fn proxy_protect_media(
    state: &AppState,
    path: String,
    fallback_content_type: &'static str,
) -> Result<Response, StatusCode> {
    let config = state.config.load().unifi.clone();
    let (client, base) = shared_authenticated_unifi_client(state, &config)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Protect media authentication failed");
            StatusCode::BAD_GATEWAY
        })?;
    let mut request = client.get(format!("{base}{path}"));
    if !config.api_key.trim().is_empty() {
        request = request.header("X-API-Key", config.api_key.trim());
    }
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *state.unifi_session.lock().await = None;
        }
        return Err(if response.status() == StatusCode::NOT_FOUND {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::BAD_GATEWAY
        });
    }
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static(fallback_content_type));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, max-age=30")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn media(State(s): State<AppState>) -> Json<MediaOverview> {
    Json(s.media.read().await.clone())
}

async fn media_library(State(s): State<AppState>) -> Json<Vec<MediaItem>> {
    Json(s.media_library.read().await.clone())
}

async fn media_automation_readiness(State(s): State<AppState>) -> Json<MediaAutomationReadiness> {
    let config = s.config.load();
    let location_configured =
        config.household.latitude.is_some() && config.household.longitude.is_some();
    drop(config);
    Json(MediaAutomationReadiness {
        location_configured,
        scenes_available: !s.scenes.read().await.is_empty(),
        players_available: !s.media.read().await.sessions.is_empty(),
        cameras_available: !s.cameras.read().await.is_empty(),
    })
}

async fn create_media_automation_preset(
    State(s): State<AppState>,
    Json(preset): Json<MediaAutomationPresetInput>,
) -> Result<(StatusCode, Json<Vec<Automation>>), StatusCode> {
    let config = s.config.load();
    if config.household.latitude.is_none() || config.household.longitude.is_none() {
        return Err(StatusCode::CONFLICT);
    }
    drop(config);
    let player = preset
        .device_name
        .as_ref()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    let sessions = s.media.read().await.sessions.clone();
    if let Some(name) = player.as_ref()
        && !sessions.iter().any(|session| session.device_name == *name)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if let Some(camera_id) = preset.camera_id.as_ref()
        && !s
            .cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == *camera_id)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let player_can_control = sessions.iter().any(|session| {
        session.supports_remote_control
            && player
                .as_ref()
                .is_none_or(|name| session.device_name.eq_ignore_ascii_case(name))
    });
    let inputs = media_automation_preset_inputs(&preset, player, player_can_control);
    for input in &inputs {
        validate_automation(&s, input).await?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(|input| Automation {
            id: Uuid::new_v4(),
            name: input.name,
            enabled: input.enabled,
            trigger: input.trigger,
            conditions: input.conditions,
            actions: input.actions,
            cooldown_seconds: input.cooldown_seconds,
            policy: input.policy,
            last_run: None,
        })
        .collect::<Vec<_>>();
    let mut automations = s.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    Ok((StatusCode::CREATED, Json(created)))
}

fn media_automation_preset_inputs(
    preset: &MediaAutomationPresetInput,
    player: Option<String>,
    player_can_control: bool,
) -> Vec<AutomationInput> {
    let label = player.clone().unwrap_or_else(|| "Media".into());
    let restore_key = format!(
        "media_{}",
        label
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase)
            .take(48)
            .collect::<String>()
    );
    let mut inputs = vec![
        AutomationInput {
            name: format!("{label} movie lighting"),
            enabled: true,
            trigger: AutomationTrigger::MediaPlayback {
                device_name: player.clone(),
                state: MediaPlaybackState::Playing,
            },
            conditions: vec![AutomationCondition::SunBelowHorizon { offset_minutes: 0 }],
            actions: vec![AutomationAction::ActivateSceneWithRestore {
                scene_id: preset.scene_id,
                restore_key: restore_key.clone(),
            }],
            cooldown_seconds: 300,
            policy: AutomationPolicy::default(),
        },
        AutomationInput {
            name: format!("Restore lights after {label}"),
            enabled: true,
            trigger: AutomationTrigger::MediaPlayback {
                device_name: player.clone(),
                state: MediaPlaybackState::Stopped,
            },
            conditions: Vec::new(),
            actions: vec![AutomationAction::RestoreScene {
                restore_key: restore_key.clone(),
            }],
            cooldown_seconds: 5,
            policy: AutomationPolicy::default(),
        },
    ];
    if let Some(camera_id) = preset.camera_id.clone() {
        let mut actions = Vec::new();
        if player_can_control {
            actions.push(AutomationAction::ControlMedia {
                device_name: player,
                command: MediaControlAction::Pause,
            });
        }
        if let Some(scene_id) = preset.attention_scene_id {
            actions.push(AutomationAction::ActivateScene { scene_id });
        }
        actions.push(AutomationAction::CreateNotification {
            message: if player_can_control {
                "A person was detected outside. Playback has been paused."
            } else {
                "A person was detected outside. This player does not allow remote pause."
            }
            .into(),
        });
        inputs.push(AutomationInput {
            name: "Pause media for balcony activity".into(),
            enabled: true,
            trigger: AutomationTrigger::CameraEvent {
                camera_id: Some(camera_id),
                kind: Some(CameraEventKind::SmartDetection),
                detection: Some(CameraDetectionKind::Person),
            },
            conditions: vec![AutomationCondition::SunBelowHorizon { offset_minutes: 0 }],
            actions,
            cooldown_seconds: 60,
            policy: AutomationPolicy::default(),
        });
    }
    inputs
}

async fn integration_controllers(
    State(s): State<AppState>,
) -> Json<Vec<IntegrationControllerStatus>> {
    let config = s.config.load();
    let bluetooth_enabled = config.bluetooth.enabled;
    drop(config);
    let zigbee = s.zigbee.status().await;
    let matter = s.matter.status().await;
    let homekit = s.homekit.status().await;
    let zwave = s.zwave.status().await;
    let bluetooth_status = s.bluetooth_status.read().await.clone();
    Json(vec![
        IntegrationControllerStatus {
            id: "zigbee".into(),
            name: "Native Zigbee".into(),
            enabled: zigbee.enabled,
            status: serde_json::to_value(&zigbee.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: zigbee.detail,
        },
        IntegrationControllerStatus {
            id: "matter".into(),
            name: "Matter controller".into(),
            enabled: matter.enabled,
            status: serde_json::to_value(&matter.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: matter.detail,
        },
        IntegrationControllerStatus {
            id: "homekit".into(),
            name: "HomeKit Controller".into(),
            enabled: homekit.enabled,
            status: serde_json::to_value(&homekit.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: homekit.detail,
        },
        IntegrationControllerStatus {
            id: "zwave".into(),
            name: "Z-Wave controller".into(),
            enabled: zwave.enabled,
            status: serde_json::to_value(&zwave.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: zwave.detail,
        },
        IntegrationControllerStatus {
            id: "bluetooth".into(),
            name: "Bluetooth / BTHome".into(),
            enabled: bluetooth_enabled,
            status: bluetooth_status,
            detail: "Direct local advertisements, including encrypted BTHome devices.".into(),
        },
    ])
}

fn integration_settings_snapshot(config: &Config, config_writable: bool) -> IntegrationSettings {
    IntegrationSettings {
        config_writable,
        zigbee: ZigbeeIntegrationSettings {
            enabled: config.zigbee.enabled,
            transport: config.zigbee.transport.clone(),
            channel: config.zigbee.channel,
        },
        bluetooth: BluetoothIntegrationSettings {
            enabled: config.bluetooth.enabled,
            adapter: config.bluetooth.adapter.clone(),
            active_scan: config.bluetooth.active_scan,
            encrypted_device_count: config.bluetooth.keys.len(),
            gatt_device_count: config.bluetooth.gatt_devices.len(),
        },
        matter: MatterIntegrationSettings {
            enabled: config.matter.enabled,
            production_attestation: !config.matter.allow_test_roots
                && !config.matter.paa_roots.trim().is_empty()
                && !config.matter.cd_roots.trim().is_empty(),
            allow_test_roots: config.matter.allow_test_roots,
            paa_roots: config.matter.paa_roots.clone(),
            cd_roots: config.matter.cd_roots.clone(),
            paa_roots_configured: !config.matter.paa_roots.trim().is_empty(),
            cd_roots_configured: !config.matter.cd_roots.trim().is_empty(),
            thread_credentials_configured: !config.matter.thread_dataset_hex.trim().is_empty(),
            wifi_credentials_configured: !config.matter.wifi_ssid.trim().is_empty(),
        },
        homekit: HomeKitIntegrationSettings {
            enabled: config.homekit.enabled,
            pairing_storage: config.homekit.pairing_storage.clone(),
        },
        zwave: ZWaveIntegrationSettings {
            enabled: config.zwave.enabled,
            serial_port: config.zwave.serial_port.clone(),
            driver_script: config.zwave.driver_script.clone(),
            cache_dir: config.zwave.cache_dir.clone(),
            security_keys_configured: zwave_keys_configured(&config.zwave),
        },
    }
}

fn zwave_keys_configured(config: &config::ZWaveConfig) -> bool {
    [
        &config.s2_access_control_key,
        &config.s2_authenticated_key,
        &config.s2_unauthenticated_key,
        &config.s0_legacy_key,
        &config.s2_lr_access_control_key,
        &config.s2_lr_authenticated_key,
    ]
    .into_iter()
    .all(|key| hex::decode(key).is_ok_and(|bytes| bytes.len() == 16))
}

async fn integration_settings(State(state): State<AppState>) -> Json<IntegrationSettings> {
    let config = state.config.load();
    Json(integration_settings_snapshot(
        &config,
        state.config_path.is_some(),
    ))
}

async fn update_integration_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateIntegrationSettingsInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = state.config_path.as_ref().cloned().ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing integrations."
                .into(),
        )
    })?;
    let mut next = (*state.config.load_full()).clone();
    match input {
        UpdateIntegrationSettingsInput::Zigbee {
            enabled,
            transport,
            channel,
        } => {
            next.zigbee.enabled = enabled;
            next.zigbee.transport = transport.trim().to_owned();
            next.zigbee.channel = channel;
        }
        UpdateIntegrationSettingsInput::Bluetooth {
            enabled,
            adapter,
            active_scan,
        } => {
            next.bluetooth.enabled = enabled;
            next.bluetooth.adapter = adapter.trim().to_owned();
            next.bluetooth.active_scan = active_scan;
        }
        UpdateIntegrationSettingsInput::Matter {
            enabled,
            allow_test_roots,
            paa_roots,
            cd_roots,
            thread_dataset_hex,
            wifi_ssid,
            wifi_password,
        } => {
            next.matter.enabled = enabled;
            next.matter.allow_test_roots = allow_test_roots;
            if let Some(value) = paa_roots {
                next.matter.paa_roots = value.trim().to_owned();
            }
            if let Some(value) = cd_roots {
                next.matter.cd_roots = value.trim().to_owned();
            }
            if let Some(value) = thread_dataset_hex {
                next.matter.thread_dataset_hex = value.trim().to_owned();
            }
            if let Some(value) = wifi_ssid {
                next.matter.wifi_ssid = value.trim().to_owned();
            }
            if let Some(value) = wifi_password {
                next.matter.wifi_password = value;
            }
        }
        UpdateIntegrationSettingsInput::Homekit {
            enabled,
            pairing_storage,
        } => {
            next.homekit.enabled = enabled;
            next.homekit.pairing_storage = pairing_storage.trim().to_owned();
        }
        UpdateIntegrationSettingsInput::Zwave {
            enabled,
            serial_port,
            driver_script,
            cache_dir,
        } => {
            next.zwave.enabled = enabled;
            next.zwave.serial_port = serial_port.trim().to_owned();
            next.zwave.driver_script = driver_script.trim().to_owned();
            next.zwave.cache_dir = cache_dir.trim().to_owned();
            if enabled && !zwave_keys_configured(&next.zwave) {
                next.zwave.s2_access_control_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_unauthenticated_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s0_legacy_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_lr_access_control_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_lr_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
            }
        }
    }
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<Config, anyhow::Error>(next)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "integration configuration updated");
    Ok(Json(integration_settings_snapshot(&saved, true)))
}

async fn matter_commissioning_status(
    State(state): State<AppState>,
) -> Json<MatterCommissioningStatus> {
    Json(state.matter.status().await)
}

async fn homekit_status(State(state): State<AppState>) -> Json<HomeKitControllerStatus> {
    Json(state.homekit.status().await)
}

async fn discover_homekit(
    State(state): State<AppState>,
) -> Result<Json<HomeKitControllerStatus>, (StatusCode, String)> {
    state
        .homekit
        .discover()
        .await
        .map(Json)
        .map_err(homekit_api_error)
}

async fn pair_homekit(
    State(state): State<AppState>,
    Json(input): Json<HomeKitPairInput>,
) -> Result<Json<HomeKitControllerStatus>, (StatusCode, String)> {
    state
        .homekit
        .pair(input)
        .await
        .map(Json)
        .map_err(homekit_api_error)
}

fn homekit_api_error(error: homekit::HomeKitError) -> (StatusCode, String) {
    let status = match error {
        homekit::HomeKitError::InvalidSetupCode => StatusCode::UNPROCESSABLE_ENTITY,
        homekit::HomeKitError::AccessoryNotFound => StatusCode::NOT_FOUND,
        homekit::HomeKitError::ControllerUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        homekit::HomeKitError::Protocol(_) | homekit::HomeKitError::UnsupportedCommand => {
            StatusCode::BAD_GATEWAY
        }
    };
    (status, error.to_string())
}

async fn zwave_status(State(state): State<AppState>) -> Json<ZWaveControllerStatus> {
    Json(state.zwave.status().await)
}

async fn zwave_operation(
    State(state): State<AppState>,
    Json(input): Json<ZWaveOperationInput>,
) -> Result<Json<ZWaveControllerStatus>, (StatusCode, String)> {
    state
        .zwave
        .operate(input)
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

async fn zwave_backup_status(State(state): State<AppState>) -> Json<ZWaveBackupStatus> {
    Json(state.zwave.backup_status().await)
}

async fn create_zwave_backup(
    State(state): State<AppState>,
) -> Result<Json<ZWaveBackupStatus>, (StatusCode, String)> {
    state
        .zwave
        .create_backup()
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

async fn export_zwave_backup(
    State(state): State<AppState>,
) -> Result<Json<ZWaveNetworkBackup>, (StatusCode, String)> {
    state
        .zwave
        .export_backup()
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

async fn restore_zwave_backup(
    State(state): State<AppState>,
    Json(input): Json<RestoreZWaveNetworkInput>,
) -> Result<Json<ZWaveControllerStatus>, (StatusCode, String)> {
    state
        .zwave
        .restore_backup(input)
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

fn zwave_api_error(error: zwave::ZWaveError) -> (StatusCode, String) {
    let status = match error {
        zwave::ZWaveError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        zwave::ZWaveError::InvalidInput(_) => StatusCode::UNPROCESSABLE_ENTITY,
        zwave::ZWaveError::Driver(_) => StatusCode::BAD_GATEWAY,
        zwave::ZWaveError::Backup(_) => StatusCode::CONFLICT,
    };
    (status, error.to_string())
}

async fn commission_matter_device(
    State(state): State<AppState>,
    Json(input): Json<MatterCommissionInput>,
) -> Result<Json<MatterCommissioningStatus>, (StatusCode, String)> {
    let status = state.matter.commission(input).await.map_err(|error| {
        let code = match error {
            matter::MatterServiceError::InvalidInput
            | matter::MatterServiceError::ThreadCredentialsMissing
            | matter::MatterServiceError::WifiCredentialsMissing => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            matter::MatterServiceError::ControllerUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            matter::MatterServiceError::Commissioning(_)
            | matter::MatterServiceError::Command(_)
            | matter::MatterServiceError::UnsupportedCommand => StatusCode::BAD_GATEWAY,
        };
        (code, error.to_string())
    })?;
    let _ = state.tx.send(RealtimeEvent::MatterChanged);
    Ok(Json(status))
}

async fn zigbee_commissioning_status(
    State(state): State<AppState>,
) -> Json<ZigbeeCommissioningStatus> {
    Json(state.zigbee.status().await)
}

async fn zigbee_diagnostics(State(state): State<AppState>) -> Json<ZigbeeDiagnostics> {
    Json(state.zigbee.diagnostics().await)
}

async fn start_zigbee_commissioning(
    State(state): State<AppState>,
    Json(input): Json<StartZigbeeCommissioningInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, StatusCode> {
    state
        .zigbee
        .start_commissioning(input.duration_seconds)
        .await
        .map(Json)
        .map_err(|error| match error {
            zigbee::StartCommissioningError::InvalidDuration => StatusCode::UNPROCESSABLE_ENTITY,
            zigbee::StartCommissioningError::ControllerUnavailable => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            zigbee::StartCommissioningError::Coordinator(_) => StatusCode::BAD_GATEWAY,
        })
}

async fn stop_zigbee_commissioning(
    State(state): State<AppState>,
) -> Result<Json<ZigbeeCommissioningStatus>, StatusCode> {
    state
        .zigbee
        .stop_commissioning()
        .await
        .map(Json)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

async fn create_zigbee_network(
    State(s): State<AppState>,
    Json(input): Json<CreateZigbeeNetworkInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, (StatusCode, String)> {
    s.zigbee
        .create_network(&input.confirmation)
        .await
        .map(Json)
        .map_err(|error| {
            let status = match error {
                zigbee::CreateNetworkError::ConfirmationRequired => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                zigbee::CreateNetworkError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                zigbee::CreateNetworkError::ControllerNotFailed => StatusCode::CONFLICT,
                zigbee::CreateNetworkError::Backup(_) => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string())
        })
}

async fn zigbee_backup_status(State(state): State<AppState>) -> Json<ZigbeeBackupStatus> {
    Json(state.zigbee.backup_status().await)
}

async fn export_zigbee_backup(State(state): State<AppState>) -> Response {
    let backup = match state.zigbee.export_backup().await {
        Ok(backup) => backup,
        Err(error) => {
            return (StatusCode::NOT_FOUND, error.to_string()).into_response();
        }
    };
    let body = match serde_json::to_vec_pretty(&backup) {
        Ok(body) => body,
        Err(error) => {
            tracing::error!(%error, "could not serialize Zigbee network backup");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=haven-zigbee-network.json"),
    );
    response
}

async fn restore_zigbee_network(
    State(state): State<AppState>,
    Json(input): Json<RestoreZigbeeNetworkInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, (StatusCode, String)> {
    state
        .zigbee
        .restore_network(input)
        .await
        .map(Json)
        .map_err(|error| {
            let status = match error {
                zigbee::RestoreNetworkError::ConfirmationRequired
                | zigbee::RestoreNetworkError::InvalidBackup(_) => StatusCode::UNPROCESSABLE_ENTITY,
                zigbee::RestoreNetworkError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                zigbee::RestoreNetworkError::Busy => StatusCode::CONFLICT,
                zigbee::RestoreNetworkError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string())
        })
}

async fn zigbee_ota_status(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
) -> Result<Json<ZigbeeOtaStatus>, StatusCode> {
    let address = zigbee_device_address(&state, device_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(state.zigbee.ota_status(&address).await))
}

async fn start_zigbee_ota(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
    request: Request,
) -> Result<Json<ZigbeeOtaStatus>, (StatusCode, String)> {
    let address = zigbee_device_address(&state, device_id).await.ok_or((
        StatusCode::NOT_FOUND,
        "native Zigbee device not found".into(),
    ))?;
    let bytes = to_bytes(request.into_body(), 64 * 1024 * 1024)
        .await
        .map_err(|error| (StatusCode::PAYLOAD_TOO_LARGE, error.to_string()))?;
    state
        .zigbee
        .schedule_ota(&address, bytes.to_vec())
        .await
        .map(Json)
        .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error))
}

async fn cancel_zigbee_ota(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
) -> Result<Json<ZigbeeOtaStatus>, (StatusCode, String)> {
    let address = zigbee_device_address(&state, device_id).await.ok_or((
        StatusCode::NOT_FOUND,
        "native Zigbee device not found".into(),
    ))?;
    state
        .zigbee
        .cancel_ota(&address)
        .await
        .map(Json)
        .map_err(|error| (StatusCode::CONFLICT, error))
}

async fn zigbee_device_address(state: &AppState, device_id: Uuid) -> Option<String> {
    state
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| {
            device.id == device_id && device.metadata.protocol.as_deref() == Some("zigbee")
        })
        .and_then(|device| device.metadata.address.clone())
}

async fn media_session_command(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(command): Json<MediaCommand>,
) -> Result<StatusCode, StatusCode> {
    let session = s
        .media
        .read()
        .await
        .sessions
        .iter()
        .find(|session| session.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !session.supports_remote_control {
        return Err(StatusCode::CONFLICT);
    }
    if !safe_jellyfin_id(&id) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let config = s.config.load().jellyfin.clone();
    if !config.enabled || config.api_key.trim().is_empty() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let base = config.base_url.trim_end_matches('/');
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut request = match command {
        MediaCommand::PlayPause => client.post(format!("{base}/Sessions/{id}/Playing/PlayPause")),
        MediaCommand::Pause => client.post(format!("{base}/Sessions/{id}/Playing/Pause")),
        MediaCommand::Resume => client.post(format!("{base}/Sessions/{id}/Playing/Unpause")),
        MediaCommand::Stop => client.post(format!("{base}/Sessions/{id}/Playing/Stop")),
        MediaCommand::Next => client.post(format!("{base}/Sessions/{id}/Playing/NextTrack")),
        MediaCommand::Previous => {
            client.post(format!("{base}/Sessions/{id}/Playing/PreviousTrack"))
        }
        MediaCommand::Seek { position_seconds } => {
            let ticks = position_seconds
                .checked_mul(10_000_000)
                .ok_or(StatusCode::BAD_REQUEST)?;
            client
                .post(format!("{base}/Sessions/{id}/Playing/Seek"))
                .query(&[("SeekPositionTicks", ticks)])
        }
        MediaCommand::PlayItem { item_id } => {
            if !safe_jellyfin_id(&item_id)
                || !s
                    .media_library
                    .read()
                    .await
                    .iter()
                    .any(|item| item.id == item_id)
            {
                return Err(StatusCode::NOT_FOUND);
            }
            client
                .post(format!("{base}/Sessions/{id}/Playing"))
                .query(&[("PlayCommand", "PlayNow"), ("ItemIds", item_id.as_str())])
        }
    };
    request = request.header("X-Emby-Token", config.api_key.trim());
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), session = %session.device_name, "Jellyfin rejected a media command");
        return Err(StatusCode::BAD_GATEWAY);
    }
    record_activity(
        &s,
        "media",
        format!("{} received a playback command", session.device_name),
        "A household media control was requested.".into(),
        "Jellyfin accepted the command through its local API.".into(),
    )
    .await;
    let refresh_state = s.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let config = refresh_state.config.load().jellyfin.clone();
        if let Ok(overview) = fetch_jellyfin_overview(&config).await {
            *refresh_state.media.write().await = overview;
            let _ = refresh_state.tx.send(RealtimeEvent::MediaChanged);
        }
    });
    Ok(StatusCode::ACCEPTED)
}

fn safe_jellyfin_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

async fn media_item_image(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CameraSnapshotQuery>,
) -> Result<Response, StatusCode> {
    let session_item = s
        .media
        .read()
        .await
        .sessions
        .iter()
        .any(|session| session.item_id.as_deref() == Some(&id));
    let library_item = s
        .media_library
        .read()
        .await
        .iter()
        .any(|item| item.id == id);
    if !safe_jellyfin_id(&id) || (!session_item && !library_item) {
        return Err(StatusCode::NOT_FOUND);
    }
    let config = s.config.load().jellyfin.clone();
    let width = query.width.unwrap_or(640).clamp(160, 1920);
    let mut request = reqwest::Client::new().get(format!(
        "{}/Items/{id}/Images/Primary?maxWidth={width}&quality=90",
        config.base_url.trim_end_matches('/')
    ));
    request = request.header("X-Emby-Token", config.api_key.trim());
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        return Err(if response.status() == StatusCode::NOT_FOUND {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::BAD_GATEWAY
        });
    }
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, max-age=300")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Deserialize)]
struct CameraSnapshotQuery {
    width: Option<u32>,
    height: Option<u32>,
}

async fn camera_snapshot(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CameraSnapshotQuery>,
) -> Result<Response, StatusCode> {
    if let Some(target) = s
        .config
        .load()
        .generic_camera
        .cameras
        .iter()
        .find(|target| integrations::generic_camera::camera_id(&target.id) == id)
        .cloned()
    {
        if !s.config.load().generic_camera.enabled {
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
        let response = integrations::generic_camera::request_snapshot(&target)
            .await
            .map_err(|error| {
                tracing::warn!(camera = %target.id, %error, "generic camera snapshot failed");
                StatusCode::BAD_GATEWAY
            })?;
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .cloned()
            .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, content_type)
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from_stream(response.bytes_stream()))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    if let Ok(device_id) = Uuid::parse_str(&id) {
        let name = s
            .home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| {
                device.id == device_id
                    && device_is_virtual(device)
                    && device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::CameraStream)
            })
            .map(|device| device.name.clone());
        if let Some(name) = name {
            let width = query.width.unwrap_or(1280).clamp(320, 2688);
            let height = query.height.unwrap_or(720).clamp(180, 1512);
            let safe_name = name
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#111318"/><circle cx="50%" cy="45%" r="54" fill="none" stroke="#6d7480" stroke-width="5"/><circle cx="50%" cy="45%" r="19" fill="#6d7480"/><text x="50%" y="62%" fill="#f4f5f7" font-family="system-ui,sans-serif" font-size="30" text-anchor="middle">{safe_name}</text><text x="50%" y="69%" fill="#8f98a6" font-family="system-ui,sans-serif" font-size="20" text-anchor="middle">Virtual live preview</text></svg>"##
            );
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/svg+xml")
                .header(header::CACHE_CONTROL, "no-store")
                .body(Body::from(svg))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    if !s.cameras.read().await.iter().any(|camera| camera.id == id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let width = query.width.unwrap_or(1280).clamp(320, 2688);
    let height = query.height.unwrap_or(720).clamp(180, 1512);
    let config = s.config.load().unifi.clone();
    let (client, base) = shared_authenticated_unifi_client(&s, &config)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Protect snapshot authentication failed");
            StatusCode::BAD_GATEWAY
        })?;
    let response = request_camera_snapshot(&client, &base, &config, &id, width, height)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *s.unifi_session.lock().await = None;
        }
        return Err(StatusCode::BAD_GATEWAY);
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CACHE_CONTROL, "no-store, max-age=0")
        .body(Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn request_camera_snapshot(
    client: &reqwest::Client,
    base: &str,
    config: &config::UnifiConfig,
    id: &str,
    width: u32,
    height: u32,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut request = client.get(format!(
        "{base}/proxy/protect/api/cameras/{id}/snapshot?width={width}&height={height}"
    ));
    if !config.api_key.trim().is_empty() {
        request = request.header("X-API-Key", config.api_key.trim());
    }
    request.send().await
}
async fn areas(State(s): State<AppState>) -> Json<Vec<Area>> {
    Json(s.home.read().await.areas.clone())
}
async fn create_area(
    State(s): State<AppState>,
    Json(input): Json<AreaInput>,
) -> Result<(StatusCode, Json<Area>), StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if home
        .areas
        .iter()
        .any(|area| area.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let area = Area {
        id: Uuid::new_v4(),
        name: name.into(),
    };
    home.areas.push(area.clone());
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok((StatusCode::CREATED, Json(area)))
}
async fn update_area(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AreaInput>,
) -> Result<Json<Area>, StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if home
        .areas
        .iter()
        .any(|area| area.id != id && area.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let area = home
        .areas
        .iter_mut()
        .find(|area| area.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    area.name = name.into();
    let area = area.clone();
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(Json(area))
}
async fn delete_area(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut home = s.home.write().await;
    if home.rooms.iter().any(|room| room.area_id == Some(id)) {
        return Err(StatusCode::CONFLICT);
    }
    let before = home.areas.len();
    home.areas.retain(|area| area.id != id);
    if home.areas.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(StatusCode::NO_CONTENT)
}
fn valid_structure_name(value: &str) -> Result<&str, StatusCode> {
    let value = value.trim();
    if value.is_empty() || value.len() > 80 {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    } else {
        Ok(value)
    }
}
async fn rooms(State(s): State<AppState>) -> Json<Vec<Room>> {
    Json(s.home.read().await.rooms.clone())
}
async fn update_room(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<RoomInput>,
) -> Result<Json<Room>, StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if input
        .area_id
        .is_some_and(|id| !home.areas.iter().any(|area| area.id == id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if home
        .rooms
        .iter()
        .any(|room| room.id != id && room.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let room = home
        .rooms
        .iter_mut()
        .find(|room| room.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    room.name = name.into();
    room.area_id = input.area_id;
    for device in &mut room.devices {
        device.room_id = room.id;
    }
    let room = room.clone();
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(Json(room))
}
async fn room(State(s): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Room>, StatusCode> {
    s.home
        .read()
        .await
        .rooms
        .iter()
        .find(|r| r.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
async fn devices(State(s): State<AppState>) -> Json<Vec<Device>> {
    Json(
        s.home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|r| r.devices.clone())
            .collect(),
    )
}
async fn device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Device>, StatusCode> {
    s.home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|r| &r.devices)
        .find(|d| d.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn device_detail(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DeviceDetail>, StatusCode> {
    let (device, room_name) = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .find_map(|room| {
                room.devices
                    .iter()
                    .find(|device| device.id == id)
                    .cloned()
                    .map(|device| (device, room.name.clone()))
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let integration_status = device_integration_status(&s, &device).await;
    let timeout = s.config.load().devices.availability_timeout_seconds;
    let diagnostics =
        build_device_diagnostics(&device, Utc::now(), timeout, integration_status.as_deref());
    let scenes = s.scenes.read().await.clone();
    let scene_ids = related_scene_ids(&device, &scenes);
    let automation_ids = related_automation_ids(
        &device,
        &s.automations.read().await,
        &scene_ids.iter().copied().collect(),
    );
    let events = load_device_timeline(&s, &device).await;
    Ok(Json(DeviceDetail {
        device,
        room_name,
        diagnostics,
        events,
        automation_ids,
        scene_ids,
    }))
}

async fn device_certifications(State(state): State<AppState>) -> Json<Vec<DeviceCertification>> {
    Json(state.certifications.read().await.iter().cloned().collect())
}

async fn device_certification(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DeviceCertification>, StatusCode> {
    state
        .certifications
        .read()
        .await
        .iter()
        .find(|certification| certification.device_id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn run_device_certification(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<DeviceCertification>), StatusCode> {
    let (device, room_name) = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .find_map(|room| {
                room.devices
                    .iter()
                    .find(|device| device.id == id)
                    .cloned()
                    .map(|device| (device, room.name.clone()))
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let events = load_device_timeline(&state, &device).await;
    let sensor_capability_ids = device
        .capabilities
        .iter()
        .filter(|capability| !capability.writable && capability.value.number().is_some())
        .map(|capability| capability.id)
        .collect::<Vec<_>>();
    let history_exists = if sensor_capability_ids.is_empty() {
        false
    } else if let Some(pool) = &state.pool {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM sensor_history WHERE capability_id = ANY($1))",
        )
        .bind(&sensor_capability_ids)
        .fetch_one(pool)
        .await
        .unwrap_or(false)
    } else {
        state
            .history
            .read()
            .await
            .iter()
            .any(|point| sensor_capability_ids.contains(&point.capability_id))
    };
    let scenes = state.scenes.read().await.clone();
    let scene_ids = related_scene_ids(&device, &scenes);
    let automation_ids = related_automation_ids(
        &device,
        &state.automations.read().await,
        &scene_ids.iter().copied().collect(),
    );
    let certification = build_device_certification(
        &device,
        room_name,
        &events,
        history_exists,
        !automation_ids.is_empty(),
    );
    {
        let mut certifications = state.certifications.write().await;
        certifications.retain(|existing| existing.device_id != id);
        certifications.push_front(certification.clone());
        certifications.truncate(500);
    }
    persist_platform_now(&state).await;
    record_activity(
        &state,
        "device",
        format!("{} acceptance check completed", device.name),
        "Haven inspected live evidence without changing device state.".into(),
        format!("Result: {:?}.", certification.state),
    )
    .await;
    Ok((StatusCode::CREATED, Json(certification)))
}

fn certification_check(
    id: &str,
    label: &str,
    status: CertificationCheckStatus,
    detail: impl Into<String>,
) -> DeviceCertificationCheck {
    DeviceCertificationCheck {
        id: id.into(),
        label: label.into(),
        status,
        detail: detail.into(),
    }
}

fn build_device_certification(
    device: &Device,
    room_name: String,
    events: &[DeviceTimelineEvent],
    history_exists: bool,
    automated: bool,
) -> DeviceCertification {
    let virtual_device = device.metadata.integration.as_deref() == Some("virtual")
        || device.metadata.protocol.as_deref() == Some("virtual");
    let identity_complete = device.metadata.protocol.is_some()
        && device.metadata.manufacturer.is_some()
        && device.metadata.model.is_some();
    let telemetry_seen = events
        .iter()
        .any(|event| event.event_type == "device_state_changed");
    let writable = device
        .capabilities
        .iter()
        .any(|capability| capability.writable);
    let command_seen = events.iter().any(|event| {
        event.event_type == "device_command_sent"
            || matches!(event.source.as_str(), "api" | "automation" | "scene")
    });
    let sensor = device
        .capabilities
        .iter()
        .any(|capability| !capability.writable && capability.value.number().is_some());
    let firmware = device.capabilities.iter().find_map(|capability| {
        (capability.kind == CapabilityKind::UpdateVersion)
            .then(|| match &capability.value {
                CapabilityValue::Text(value) if !value.trim().is_empty() => Some(value.clone()),
                _ => None,
            })
            .flatten()
    });
    let checks = vec![
        certification_check(
            "identity",
            "Product identity",
            if virtual_device {
                CertificationCheckStatus::NotApplicable
            } else if identity_complete {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if virtual_device {
                "Virtual devices are test fixtures, not hardware models."
            } else if identity_complete {
                "Protocol, manufacturer, and model are known."
            } else {
                "Manufacturer or model identification has not arrived yet."
            },
        ),
        certification_check(
            "availability",
            "Live availability",
            if device.available {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::Blocked
            },
            if device.available {
                "The integration currently reports this device online."
            } else {
                "The device must reconnect before acceptance can complete."
            },
        ),
        certification_check(
            "capabilities",
            "Typed capability model",
            if device.capabilities.is_empty() {
                CertificationCheckStatus::Blocked
            } else {
                CertificationCheckStatus::Passed
            },
            format!(
                "{} typed capabilities are available to the state and automation engines.",
                device.capabilities.len()
            ),
        ),
        certification_check(
            "telemetry",
            "Realtime event path",
            if telemetry_seen {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if telemetry_seen {
                "At least one state event passed through persistence and realtime delivery."
            } else {
                "Waiting for the device to produce its first persisted state event."
            },
        ),
        certification_check(
            "history",
            "History persistence",
            if !sensor {
                CertificationCheckStatus::NotApplicable
            } else if history_exists {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if !sensor {
                "This device has no numeric sensor values that require time-series history."
            } else if history_exists {
                "Numeric telemetry is present in local time-series storage."
            } else {
                "Waiting for the first numeric history sample."
            },
        ),
        certification_check(
            "commands",
            "Command acknowledgement",
            if !writable {
                CertificationCheckStatus::NotApplicable
            } else if command_seen {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if !writable {
                "This is a read-only device."
            } else if command_seen {
                "A command was accepted through Haven's integration boundary."
            } else {
                "Run one safe control or automation action to prove the command path."
            },
        ),
        certification_check(
            "automation",
            "Automated behaviour",
            if automated {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if automated {
                "At least one automation or coordinated scene uses this device."
            } else {
                "Install a useful automation before treating this device as production-ready."
            },
        ),
        certification_check(
            "firmware",
            "Firmware visibility",
            if virtual_device {
                CertificationCheckStatus::NotApplicable
            } else if firmware.is_some() {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            firmware
                .as_ref()
                .map(|version| format!("Device reports firmware {version}."))
                .unwrap_or_else(|| "The integration has not reported a firmware version.".into()),
        ),
    ];
    let state = if virtual_device {
        DeviceCertificationState::TestOnly
    } else if checks
        .iter()
        .any(|check| check.status == CertificationCheckStatus::Blocked)
    {
        DeviceCertificationState::Blocked
    } else if checks
        .iter()
        .any(|check| check.status == CertificationCheckStatus::NeedsEvidence)
    {
        DeviceCertificationState::NeedsEvidence
    } else {
        DeviceCertificationState::Certified
    };
    DeviceCertification {
        id: Uuid::new_v4(),
        device_id: device.id,
        device_name: device.name.clone(),
        room_name,
        manufacturer: device.metadata.manufacturer.clone(),
        model: device.metadata.model.clone(),
        protocol: device.metadata.protocol.clone(),
        firmware,
        state,
        checks,
        completed_at: Utc::now(),
    }
}

async fn device_automation_suggestions(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<AutomationSuggestion>>, StatusCode> {
    let home = state.home.read().await;
    if !home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.id == id)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(automation_suggestions_for_device(&home, id)))
}

fn automation_pack_metadata(id: &str) -> Option<(&'static str, &'static str)> {
    match id {
        "bathroom_ventilation" => Some((
            "Bathroom ventilation",
            "Dry the bathroom automatically with humidity confirmation, hysteresis, and cooldown protection.",
        )),
        "laundry_finished" => Some((
            "Laundry finished",
            "Notify after washing-machine power falls back to idle following a real active cycle.",
        )),
        "leak_response" => Some((
            "Leak response",
            "Raise a persistent safety notification from every connected water sensor.",
        )),
        "adaptive_lighting" => Some((
            "Adaptive evening lighting",
            "Use presence, darkness, and sunset context to bring on restrained lounge lighting.",
        )),
        "away_shutdown" => Some((
            "Away shutdown",
            "Turn off non-essential lighting when the household becomes confidently empty.",
        )),
        "good_night" => Some((
            "Good Night",
            "Apply the Good Night scene when Haven enters Night mode.",
        )),
        "outside_air" => Some((
            "Outside-air advice",
            "Suggest opening windows only when the lounge is warm and outside is meaningfully cooler.",
        )),
        _ => None,
    }
}

async fn automation_packs(State(state): State<AppState>) -> Json<Vec<AutomationPack>> {
    let home = state.home.read().await.clone();
    let scenes = state.scenes.read().await.clone();
    let automations = state.automations.read().await.clone();
    Json(
        [
            "bathroom_ventilation",
            "laundry_finished",
            "leak_response",
            "adaptive_lighting",
            "away_shutdown",
            "good_night",
            "outside_air",
        ]
        .into_iter()
        .map(|id| {
            let (name, description) = automation_pack_metadata(id).unwrap_or((id, id));
            match automation_pack_inputs(&home, &scenes, id) {
                Ok(inputs) => {
                    let installed = inputs.iter().all(|input| {
                        automations
                            .iter()
                            .any(|automation| automation.name == input.name)
                    });
                    AutomationPack {
                        id: id.into(),
                        name: name.into(),
                        description: description.into(),
                        state: if installed {
                            AutomationPackState::Installed
                        } else {
                            AutomationPackState::Ready
                        },
                        automation_count: inputs.len(),
                        missing_requirements: vec![],
                    }
                }
                Err(missing_requirements) => AutomationPack {
                    id: id.into(),
                    name: name.into(),
                    description: description.into(),
                    state: AutomationPackState::MissingRequirements,
                    automation_count: 0,
                    missing_requirements,
                },
            }
        })
        .collect(),
    )
}

async fn install_automation_pack(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Vec<Automation>>), (StatusCode, String)> {
    if automation_pack_metadata(&id).is_none() {
        return Err((StatusCode::NOT_FOUND, "Unknown automation pack.".into()));
    }
    let inputs = {
        let home = state.home.read().await;
        let scenes = state.scenes.read().await;
        automation_pack_inputs(&home, &scenes, &id).map_err(|missing| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("Missing: {}", missing.join(", ")),
            )
        })?
    };
    for input in &inputs {
        validate_automation(&state, input)
            .await
            .map_err(|status| (status, "Generated automation did not validate.".into()))?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(automation_from_input)
        .collect::<Vec<_>>();
    let mut automations = state.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    drop(automations);
    persist_platform_now(&state).await;
    let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    record_activity(
        &state,
        "automation",
        format!(
            "{} installed",
            automation_pack_metadata(&id).map_or(&*id, |value| value.0)
        ),
        "You selected a capability-aware household automation pack.".into(),
        format!("Haven installed {} active rules.", created.len()),
    )
    .await;
    Ok((StatusCode::CREATED, Json(created)))
}

fn automation_pack_inputs(
    home: &Home,
    scenes: &[Scene],
    id: &str,
) -> Result<Vec<AutomationInput>, Vec<String>> {
    let policy = |for_seconds, hysteresis| AutomationPolicy {
        for_seconds,
        hysteresis,
        ..AutomationPolicy::default()
    };
    let room_named = |needle: &str| {
        home.rooms
            .iter()
            .find(|room| room.name.to_ascii_lowercase().contains(needle))
    };
    match id {
        "bathroom_ventilation" => {
            let room = room_named("bathroom").ok_or_else(|| vec!["Bathroom room".into()])?;
            let humidity_device = room
                .devices
                .iter()
                .find(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Humidity)
                })
                .ok_or_else(|| vec!["Bathroom humidity sensor".into()])?;
            automation_inputs_for_device(home, humidity_device.id, "humidity_fan")
                .ok_or_else(|| vec!["Writable bathroom fan".into()])
        }
        "laundry_finished" => {
            let room = room_named("laundry").ok_or_else(|| vec!["Laundry room".into()])?;
            let (device, power) = room
                .devices
                .iter()
                .find_map(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Power
                                && capability.value.number().is_some()
                        })
                        .map(|capability| (device, capability))
                })
                .ok_or_else(|| vec!["Laundry power monitor".into()])?;
            Ok(vec![AutomationInput {
                name: format!("Notify when {} finishes", device.name),
                enabled: true,
                trigger: AutomationTrigger::NumericBelow {
                    capability_id: power.id,
                    value: 5.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    message: "The laundry cycle has finished.".into(),
                }],
                cooldown_seconds: 1_800,
                policy: policy(120, 3.0),
            }])
        }
        "leak_response" => {
            let rules = home
                .rooms
                .iter()
                .flat_map(|room| {
                    room.devices.iter().flat_map(move |device| {
                        device.capabilities.iter().filter_map(move |capability| {
                            if matches!(capability.kind, CapabilityKind::MoistureDetected) {
                                Some(AutomationInput {
                                    name: format!("Urgent leak alert from {}", device.name),
                                    enabled: true,
                                    trigger: AutomationTrigger::BooleanBecameTrue {
                                        capability_id: capability.id,
                                    },
                                    conditions: vec![],
                                    actions: vec![AutomationAction::CreateNotification {
                                        message: format!(
                                            "Water leak detected by {} in {}.",
                                            device.name, room.name
                                        ),
                                    }],
                                    cooldown_seconds: 60,
                                    policy: AutomationPolicy::default(),
                                })
                            } else {
                                None
                            }
                        })
                    })
                })
                .collect::<Vec<_>>();
            (!rules.is_empty())
                .then_some(rules)
                .ok_or_else(|| vec!["At least one water-leak sensor".into()])
        }
        "adaptive_lighting" => {
            let room = room_named("lounge")
                .or_else(|| room_named("living"))
                .ok_or_else(|| vec!["Lounge room".into()])?;
            let presence = room
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| {
                    matches!(
                        capability.kind,
                        CapabilityKind::Occupancy
                            | CapabilityKind::Presence
                            | CapabilityKind::Motion
                    ) && capability.value.boolean().is_some()
                })
                .ok_or_else(|| vec!["Lounge presence sensor".into()])?;
            let illuminance = room
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| {
                    capability.kind == CapabilityKind::Illuminance
                        && capability.value.number().is_some()
                })
                .ok_or_else(|| vec!["Lounge illuminance sensor".into()])?;
            let actions =
                room.devices
                    .iter()
                    .flat_map(|device| {
                        device.capabilities.iter().filter_map(move |capability| {
                            match capability.kind {
                                CapabilityKind::Switch
                                    if capability.writable
                                        && ["light", "lamp", "backlight"].iter().any(|word| {
                                            device.name.to_ascii_lowercase().contains(word)
                                        }) =>
                                {
                                    Some(AutomationAction::SetCapability {
                                        device_id: device.id,
                                        capability_id: capability.id,
                                        value: CapabilityValue::Boolean(true),
                                    })
                                }
                                CapabilityKind::Brightness if capability.writable => {
                                    Some(AutomationAction::SetCapability {
                                        device_id: device.id,
                                        capability_id: capability.id,
                                        value: CapabilityValue::Number(35.0),
                                    })
                                }
                                _ => None,
                            }
                        })
                    })
                    .collect::<Vec<_>>();
            if actions.is_empty() {
                return Err(vec!["Writable lounge light".into()]);
            }
            Ok(vec![AutomationInput {
                name: "Adaptive lounge lighting".into(),
                enabled: true,
                trigger: AutomationTrigger::BooleanBecameTrue {
                    capability_id: presence.id,
                },
                conditions: vec![
                    AutomationCondition::Comparison {
                        capability_id: illuminance.id,
                        operator: ComparisonOperator::LessThan,
                        value: CapabilityValue::Number(50.0),
                    },
                    AutomationCondition::SunBelowHorizon {
                        offset_minutes: -30,
                    },
                ],
                actions,
                cooldown_seconds: 60,
                policy: AutomationPolicy::default(),
            }])
        }
        "away_shutdown" => {
            let actions = home
                .rooms
                .iter()
                .flat_map(|room| room.devices.iter())
                .filter(|device| {
                    ["light", "lamp", "backlight"]
                        .iter()
                        .any(|word| device.name.to_ascii_lowercase().contains(word))
                })
                .filter_map(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Switch && capability.writable
                        })
                        .map(|capability| AutomationAction::SetCapability {
                            device_id: device.id,
                            capability_id: capability.id,
                            value: CapabilityValue::Boolean(false),
                        })
                })
                .collect::<Vec<_>>();
            if actions.is_empty() {
                return Err(vec!["At least one writable light".into()]);
            }
            Ok(vec![AutomationInput {
                name: "Away shutdown".into(),
                enabled: true,
                trigger: AutomationTrigger::HouseholdModeChanged {
                    mode: HouseholdMode::Away,
                },
                conditions: vec![],
                actions,
                cooldown_seconds: 0,
                policy: AutomationPolicy::default(),
            }])
        }
        "good_night" => {
            let scene = scenes
                .iter()
                .find(|scene| scene.name.eq_ignore_ascii_case("Good Night"))
                .ok_or_else(|| vec!["Good Night scene".into()])?;
            Ok(vec![AutomationInput {
                name: "Automatic Good Night".into(),
                enabled: true,
                trigger: AutomationTrigger::HouseholdModeChanged {
                    mode: HouseholdMode::Night,
                },
                conditions: vec![],
                actions: vec![AutomationAction::ActivateScene { scene_id: scene.id }],
                cooldown_seconds: 0,
                policy: AutomationPolicy::default(),
            }])
        }
        "outside_air" => {
            let lounge = room_named("lounge")
                .or_else(|| room_named("living"))
                .ok_or_else(|| vec!["Lounge room".into()])?;
            let outside = room_named("outside").ok_or_else(|| vec!["Outside room".into()])?;
            let inside_temperature = lounge
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.kind == CapabilityKind::Temperature)
                .ok_or_else(|| vec!["Lounge temperature sensor".into()])?;
            let outside_temperature = outside
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.kind == CapabilityKind::Temperature)
                .ok_or_else(|| vec!["Outside temperature sensor".into()])?;
            Ok(vec![AutomationInput {
                name: "Outside-air advice".into(),
                enabled: true,
                trigger: AutomationTrigger::NumericAbove {
                    capability_id: inside_temperature.id,
                    value: 24.0,
                },
                conditions: vec![AutomationCondition::CapabilityComparison {
                    left_capability_id: outside_temperature.id,
                    operator: ComparisonOperator::LessThan,
                    right_capability_id: inside_temperature.id,
                    margin: 2.0,
                }],
                actions: vec![AutomationAction::CreateNotification {
                    message: "It is at least 2°C cooler outside. Consider opening the windows."
                        .into(),
                }],
                cooldown_seconds: 1_800,
                policy: policy(300, 0.5),
            }])
        }
        _ => Err(vec!["Known automation pack".into()]),
    }
}

async fn install_device_automation_suggestion(
    State(state): State<AppState>,
    Path((id, key)): Path<(Uuid, String)>,
) -> Result<(StatusCode, Json<Vec<Automation>>), StatusCode> {
    let inputs = {
        let home = state.home.read().await;
        automation_inputs_for_device(&home, id, &key).ok_or(StatusCode::NOT_FOUND)?
    };
    for input in &inputs {
        validate_automation(&state, input).await?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(automation_from_input)
        .collect::<Vec<_>>();
    let mut automations = state.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    drop(automations);
    let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    record_activity(
        &state,
        "automation",
        "A device is now automated".into(),
        "You accepted a capability-aware suggestion during setup.".into(),
        format!("Haven installed {} active rule(s).", created.len()),
    )
    .await;
    Ok((StatusCode::CREATED, Json(created)))
}

fn automation_suggestions_for_device(home: &Home, device_id: Uuid) -> Vec<AutomationSuggestion> {
    [
        ("humidity_fan", "Control a nearby fan", "Run the room fan when humidity is high, then stop it after the room dries."),
        ("occupancy_lights", "Turn lights off automatically", "After the room is empty for five minutes, turn off its lights and lamps."),
        ("contact_alert", "Alert when opened", "Create a local notification whenever this door or window opens."),
        ("low_battery", "Warn before the battery runs out", "Create a notification when this device falls below 20% battery."),
        ("temperature_comfort", "Watch for an overheating room", "Notify you when this room stays above 24°C so you can act before it becomes uncomfortable."),
    ]
    .into_iter()
    .filter_map(|(key, title, description)| {
        automation_inputs_for_device(home, device_id, key).map(|automations| AutomationSuggestion {
            key: key.into(),
            title: title.into(),
            description: description.into(),
            automation_count: automations.len(),
        })
    })
    .collect()
}

fn automation_inputs_for_device(
    home: &Home,
    device_id: Uuid,
    key: &str,
) -> Option<Vec<AutomationInput>> {
    let room = home
        .rooms
        .iter()
        .find(|room| room.devices.iter().any(|device| device.id == device_id))?;
    let device = room.devices.iter().find(|device| device.id == device_id)?;
    let policy = |for_seconds, hysteresis| AutomationPolicy {
        for_seconds,
        hysteresis,
        ..AutomationPolicy::default()
    };
    match key {
        "humidity_fan" => {
            let humidity = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Humidity)?;
            let (fan, fan_capability) = room.devices.iter().find_map(|candidate| {
                candidate
                    .capabilities
                    .iter()
                    .find(|capability| {
                        capability.kind == CapabilityKind::Fan && capability.writable
                    })
                    .map(|capability| (candidate, capability))
            })?;
            Some(vec![
                AutomationInput {
                    name: format!("{} fan on when humidity is high", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::NumericAbove {
                        capability_id: humidity.id,
                        value: 70.0,
                    },
                    conditions: vec![],
                    actions: vec![AutomationAction::SetCapability {
                        device_id: fan.id,
                        capability_id: fan_capability.id,
                        value: CapabilityValue::Boolean(true),
                    }],
                    cooldown_seconds: 300,
                    policy: policy(60, 3.0),
                },
                AutomationInput {
                    name: format!("{} fan off when humidity recovers", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::NumericBelow {
                        capability_id: humidity.id,
                        value: 60.0,
                    },
                    conditions: vec![],
                    actions: vec![AutomationAction::SetCapability {
                        device_id: fan.id,
                        capability_id: fan_capability.id,
                        value: CapabilityValue::Boolean(false),
                    }],
                    cooldown_seconds: 300,
                    policy: policy(60, 3.0),
                },
            ])
        }
        "occupancy_lights" => {
            let occupancy = device.capabilities.iter().find(|capability| {
                matches!(
                    capability.kind,
                    CapabilityKind::Occupancy | CapabilityKind::Presence | CapabilityKind::Motion
                )
            })?;
            let actions = room
                .devices
                .iter()
                .filter(|candidate| {
                    candidate
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Brightness)
                        || ["light", "lamp", "backlight"]
                            .iter()
                            .any(|word| candidate.name.to_ascii_lowercase().contains(word))
                })
                .filter_map(|candidate| {
                    candidate
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Switch && capability.writable
                        })
                        .map(|capability| AutomationAction::SetCapability {
                            device_id: candidate.id,
                            capability_id: capability.id,
                            value: CapabilityValue::Boolean(false),
                        })
                })
                .collect::<Vec<_>>();
            (!actions.is_empty()).then(|| {
                vec![AutomationInput {
                    name: format!("{} lights off when the room is empty", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::BooleanBecameFalse {
                        capability_id: occupancy.id,
                    },
                    conditions: vec![],
                    actions,
                    cooldown_seconds: 300,
                    policy: policy(300, 0.0),
                }]
            })
        }
        "contact_alert" => {
            let contact = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Contact)?;
            Some(vec![AutomationInput {
                name: format!("Notify when {} opens", device.name),
                enabled: true,
                trigger: AutomationTrigger::BooleanBecameTrue {
                    capability_id: contact.id,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    message: format!("{} opened in {}.", device.name, room.name),
                }],
                cooldown_seconds: 30,
                policy: policy(0, 0.0),
            }])
        }
        "low_battery" => {
            let battery = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Battery)?;
            Some(vec![AutomationInput {
                name: format!("Warn when {} battery is low", device.name),
                enabled: true,
                trigger: AutomationTrigger::NumericBelow {
                    capability_id: battery.id,
                    value: 20.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    message: format!("{} in {} needs a new battery.", device.name, room.name),
                }],
                cooldown_seconds: 86_400,
                policy: policy(300, 5.0),
            }])
        }
        "temperature_comfort" => {
            let temperature = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Temperature)?;
            Some(vec![AutomationInput {
                name: format!("Notify when {} gets too warm", room.name),
                enabled: true,
                trigger: AutomationTrigger::NumericAbove {
                    capability_id: temperature.id,
                    value: 24.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    message: format!("{} has stayed above 24°C.", room.name),
                }],
                cooldown_seconds: 3_600,
                policy: policy(600, 1.0),
            }])
        }
        _ => None,
    }
}

fn automation_from_input(input: AutomationInput) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: input.name,
        enabled: input.enabled,
        trigger: input.trigger,
        conditions: input.conditions,
        actions: input.actions,
        cooldown_seconds: input.cooldown_seconds,
        policy: input.policy,
        last_run: None,
    }
}

async fn device_integration_status(state: &AppState, device: &Device) -> Option<String> {
    match device
        .metadata
        .integration
        .as_deref()
        .or(device.metadata.protocol.as_deref())?
        .to_ascii_lowercase()
        .as_str()
    {
        "bluetooth" | "bthome" => Some(state.bluetooth_status.read().await.clone()),
        "mqtt" | "zigbee2mqtt" => Some(state.mqtt_status.read().await.clone()),
        "zigbee" => Some(state.zigbee.integration_status().await),
        "unifi" => Some(state.unifi_status.read().await.clone()),
        _ => None,
    }
}

fn build_device_diagnostics(
    device: &Device,
    now: chrono::DateTime<Utc>,
    availability_timeout_seconds: i64,
    integration_status: Option<&str>,
) -> Vec<DeviceDiagnostic> {
    let mut diagnostics = Vec::new();
    if !device.available {
        diagnostics.push(DeviceDiagnostic {
            code: "unavailable".into(),
            severity: DeviceDiagnosticSeverity::Critical,
            label: "Device unavailable".into(),
            detail: "Haven is waiting for this device to report again.".into(),
        });
    }
    if let Some(last_seen) = device.metadata.last_seen {
        let elapsed = (now - last_seen).num_seconds().max(0);
        if elapsed > availability_timeout_seconds {
            diagnostics.push(DeviceDiagnostic {
                code: "stale".into(),
                severity: if elapsed > availability_timeout_seconds.saturating_mul(3) {
                    DeviceDiagnosticSeverity::Critical
                } else {
                    DeviceDiagnosticSeverity::Warning
                },
                label: "Telemetry is stale".into(),
                detail: format!("No update has arrived for {elapsed} seconds."),
            });
        }
    }
    if integration_status.is_some_and(|status| {
        matches!(
            status.to_ascii_lowercase().as_str(),
            "unavailable" | "disconnected" | "error" | "failed"
        )
    }) {
        diagnostics.push(DeviceDiagnostic {
            code: "integration_unavailable".into(),
            severity: DeviceDiagnosticSeverity::Critical,
            label: "Integration unavailable".into(),
            detail: "The device connection is not currently healthy.".into(),
        });
    }
    for capability in &device.capabilities {
        match (&capability.kind, &capability.value) {
            (CapabilityKind::Battery, CapabilityValue::Number(level)) if *level < 20.0 => {
                diagnostics.push(DeviceDiagnostic {
                    code: "low_battery".into(),
                    severity: if *level < 10.0 {
                        DeviceDiagnosticSeverity::Critical
                    } else {
                        DeviceDiagnosticSeverity::Warning
                    },
                    label: "Battery is low".into(),
                    detail: format!("{} has {:.0}% battery remaining.", device.name, level),
                });
            }
            (CapabilityKind::BatteryLow, CapabilityValue::Boolean(true)) => {
                diagnostics.push(DeviceDiagnostic {
                    code: "low_battery".into(),
                    severity: DeviceDiagnosticSeverity::Warning,
                    label: "Battery is low".into(),
                    detail: "The device has reported a low-battery warning.".into(),
                });
            }
            (CapabilityKind::Connectivity, CapabilityValue::Boolean(false)) => {
                diagnostics.push(DeviceDiagnostic {
                    code: "connectivity".into(),
                    severity: DeviceDiagnosticSeverity::Critical,
                    label: "Connection lost".into(),
                    detail: "The device reports that its network connection is down.".into(),
                });
            }
            (
                CapabilityKind::Smoke
                | CapabilityKind::CarbonMonoxide
                | CapabilityKind::GasDetected
                | CapabilityKind::Problem
                | CapabilityKind::Tamper,
                CapabilityValue::Boolean(true),
            ) => diagnostics.push(DeviceDiagnostic {
                code: format!("{:?}", capability.kind).to_ascii_lowercase(),
                severity: DeviceDiagnosticSeverity::Critical,
                label: format!("{} detected", capability.name),
                detail: format!("{} requires attention now.", device.name),
            }),
            (CapabilityKind::SignalStrength, CapabilityValue::Number(signal))
                if *signal < -75.0 =>
            {
                diagnostics.push(DeviceDiagnostic {
                    code: "weak_signal".into(),
                    severity: if *signal < -90.0 {
                        DeviceDiagnosticSeverity::Critical
                    } else {
                        DeviceDiagnosticSeverity::Warning
                    },
                    label: "Weak signal".into(),
                    detail: format!("Signal strength is {:.0} dBm.", signal),
                });
            }
            _ => {}
        }
    }
    if diagnostics.is_empty() {
        diagnostics.push(DeviceDiagnostic {
            code: "healthy".into(),
            severity: DeviceDiagnosticSeverity::Info,
            label: "Working normally".into(),
            detail: "No device issues are currently detected.".into(),
        });
    }
    diagnostics
}

fn related_scene_ids(device: &Device, scenes: &[Scene]) -> Vec<Uuid> {
    scenes
        .iter()
        .filter(|scene| {
            scene
                .actions
                .iter()
                .any(|action| action.device_id == device.id)
        })
        .map(|scene| scene.id)
        .collect()
}

fn related_automation_ids(
    device: &Device,
    automations: &[Automation],
    device_scene_ids: &HashSet<Uuid>,
) -> Vec<Uuid> {
    let capability_ids = device
        .capabilities
        .iter()
        .map(|capability| capability.id)
        .collect::<HashSet<_>>();
    automations
        .iter()
        .filter(|automation| {
            let trigger_related = match &automation.trigger {
                AutomationTrigger::CapabilityChanged { capability_id }
                | AutomationTrigger::NumericAbove { capability_id, .. }
                | AutomationTrigger::NumericBelow { capability_id, .. }
                | AutomationTrigger::BooleanBecameTrue { capability_id }
                | AutomationTrigger::BooleanBecameFalse { capability_id }
                | AutomationTrigger::EventReceived { capability_id, .. } => {
                    capability_ids.contains(capability_id)
                }
                _ => false,
            };
            let condition_related = automation
                .conditions
                .iter()
                .any(|condition| match condition {
                    AutomationCondition::Comparison { capability_id, .. } => {
                        capability_ids.contains(capability_id)
                    }
                    AutomationCondition::CapabilityComparison {
                        left_capability_id,
                        right_capability_id,
                        ..
                    } => {
                        capability_ids.contains(left_capability_id)
                            || capability_ids.contains(right_capability_id)
                    }
                    AutomationCondition::RoomOccupancy { room_id, .. } => {
                        *room_id == device.room_id
                    }
                    _ => false,
                });
            let action_related = automation.actions.iter().any(|action| match action {
                AutomationAction::SetCapability { device_id, .. } => *device_id == device.id,
                AutomationAction::ActivateScene { scene_id }
                | AutomationAction::ActivateSceneWithRestore { scene_id, .. } => {
                    device_scene_ids.contains(scene_id)
                }
                _ => false,
            });
            trigger_related || condition_related || action_related
        })
        .map(|automation| automation.id)
        .collect()
}

async fn load_device_timeline(state: &AppState, device: &Device) -> Vec<DeviceTimelineEvent> {
    let capability_names = device
        .capabilities
        .iter()
        .map(|capability| (capability.id, capability.name.clone()))
        .collect::<HashMap<_, _>>();
    if let Some(pool) = &state.pool {
        match sqlx::query_as::<_, StoredDeviceTimelineEvent>(
            "SELECT id,event_type,capability_id,value,source,created_at FROM events WHERE device_id=$1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(device.id)
        .fetch_all(pool)
        .await
        {
            Ok(events) => {
                return events
                    .into_iter()
                    .map(|event| DeviceTimelineEvent {
                        id: event.id,
                        device_id: device.id,
                        event_type: event.event_type,
                        capability_id: event.capability_id,
                        capability_name: event
                            .capability_id
                            .and_then(|id| capability_names.get(&id).cloned()),
                        value: event
                            .value
                            .and_then(|value| serde_json::from_value(value).ok()),
                        source: event.source,
                        timestamp: event.created_at,
                    })
                    .collect();
            }
            Err(error) => tracing::warn!(%error, "device timeline query failed"),
        }
    }
    state
        .device_events
        .read()
        .await
        .iter()
        .rev()
        .filter(|event| event.device_id == device.id)
        .take(50)
        .cloned()
        .map(|mut event| {
            event.capability_name = event
                .capability_id
                .and_then(|id| capability_names.get(&id).cloned());
            event
        })
        .collect()
}
async fn update_device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDeviceInput>,
) -> Result<Json<Device>, StatusCode> {
    let name = input.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    if !home.rooms.iter().any(|room| room.id == input.room_id) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let source_index = home
        .rooms
        .iter()
        .position(|room| room.devices.iter().any(|device| device.id == id))
        .ok_or(StatusCode::NOT_FOUND)?;
    let device_index = home.rooms[source_index]
        .devices
        .iter()
        .position(|device| device.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let mut device = home.rooms[source_index].devices.remove(device_index);
    device.name = name.into();
    device.room_id = input.room_id;
    let target = home
        .rooms
        .iter_mut()
        .find(|room| room.id == input.room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    target.devices.push(device.clone());
    Ok(Json(device))
}

async fn virtual_device_templates() -> Json<Vec<VirtualDeviceTemplateInfo>> {
    Json(seed::virtual_device_templates())
}

async fn create_virtual_device(
    State(s): State<AppState>,
    Json(input): Json<CreateVirtualDeviceInput>,
) -> Result<(StatusCode, Json<Device>), StatusCode> {
    if input
        .name
        .as_ref()
        .is_some_and(|name| name.trim().is_empty() || name.trim().chars().count() > 80)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let helper = input.helper.unwrap_or_default();
    if !seed::valid_helper_options(input.template, &helper) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    if !home.rooms.iter().any(|room| room.id == input.room_id) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if let Some(source_ids) = helper.source_capability_ids.as_ref() {
        let accepts_boolean = matches!(
            input.template,
            VirtualDeviceTemplate::Group
                | VirtualDeviceTemplate::Bayesian
                | VirtualDeviceTemplate::HistoryStats
                | VirtualDeviceTemplate::Template
                | VirtualDeviceTemplate::Alert
        );
        let valid_ids = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|device| &device.capabilities)
            .filter(|capability| {
                capability.value.number().is_some()
                    || (accepts_boolean && capability.value.boolean().is_some())
            })
            .map(|capability| capability.id)
            .collect::<HashSet<_>>();
        if !source_ids.iter().all(|id| valid_ids.contains(id)) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
    }
    if let Some(actuator_id) = helper.actuator_capability_id {
        let valid_actuator = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|device| &device.capabilities)
            .any(|capability| {
                capability.id == actuator_id
                    && capability.writable
                    && capability.value.boolean().is_some()
            });
        if !valid_actuator {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
    }
    let room_names = home.rooms.iter().map(|room| room.name.clone()).collect();
    let mut device = seed::virtual_device(
        input.template,
        input.room_id,
        room_names,
        input.name,
        helper,
    );
    home.rooms
        .iter_mut()
        .find(|room| room.id == input.room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
        .devices
        .push(device.clone());
    drop(home);
    if let Some(source_id) = device
        .metadata
        .helper
        .as_ref()
        .and_then(|definition| definition.source_capability_ids.first())
        .copied()
    {
        for (device_id, capability_id, value) in calculated_helper_updates(&s, source_id).await {
            apply_event(&s, device_id, capability_id, value, "helper").await?;
        }
        if let Some(updated) = s
            .home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|candidate| candidate.id == device.id)
            .cloned()
        {
            device = updated;
        }
    } else if let Some(definition) = device.metadata.helper.as_ref()
        && matches!(
            definition.kind,
            HelperKind::TimesOfDay | HelperKind::Workday | HelperKind::Holiday | HelperKind::Random
        )
    {
        let current = s
            .home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|candidate| &candidate.capabilities)
            .map(|capability| (capability.id, capability.value.clone()))
            .collect::<HashMap<_, _>>();
        if let Some(value) = helpers::evaluate(definition, &current, &HashMap::new())
            && let Some(capability_id) = device.capabilities.first().map(|capability| capability.id)
        {
            apply_event(&s, device.id, capability_id, value.clone(), "helper_clock").await?;
            if let Some(updated) = device
                .capabilities
                .iter_mut()
                .find(|candidate| candidate.id == capability_id)
            {
                updated.value = value;
            }
        }
    }
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::DeviceAdded {
        device: Box::new(device.clone()),
    });
    if device
        .capabilities
        .iter()
        .any(|capability| capability.kind == CapabilityKind::CameraStream)
    {
        let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    }
    record_activity(
        &s,
        "device",
        format!("{} added", device.name),
        "A virtual test device was added.".into(),
        "It is using the same state and automation pipeline as physical hardware.".into(),
    )
    .await;
    Ok((StatusCode::CREATED, Json(device)))
}

async fn delete_virtual_device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut home = s.home.write().await;
    let (room_index, device_index) = home
        .rooms
        .iter()
        .enumerate()
        .find_map(|(room_index, room)| {
            room.devices
                .iter()
                .position(|device| device.id == id)
                .map(|device_index| (room_index, device_index))
        })
        .ok_or(StatusCode::NOT_FOUND)?;
    if home.rooms[room_index].devices[device_index]
        .metadata
        .integration
        .as_deref()
        .is_none_or(|integration| !matches!(integration, "virtual" | "helper"))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    let device = home.rooms[room_index].devices.remove(device_index);
    drop(home);
    let ids = std::iter::once(device.id.to_string())
        .chain(
            device
                .capabilities
                .iter()
                .map(|capability| capability.id.to_string()),
        )
        .collect::<Vec<_>>();
    s.scenes
        .write()
        .await
        .iter_mut()
        .for_each(|scene| scene.actions.retain(|action| action.device_id != id));
    s.automations.write().await.retain(|automation| {
        serde_json::to_string(automation)
            .is_ok_and(|document| !ids.iter().any(|id| document.contains(id)))
    });
    s.certifications
        .write()
        .await
        .retain(|certification| certification.device_id != id);
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::DeviceRemoved { device_id: id });
    if device
        .capabilities
        .iter()
        .any(|capability| capability.kind == CapabilityKind::CameraStream)
    {
        let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    }
    record_activity(
        &s,
        "device",
        format!("{} removed", device.name),
        "A virtual test device was removed.".into(),
        "Related scene actions and automations were cleaned up.".into(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
async fn command(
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

async fn dispatch_capability_command(
    s: &AppState,
    id: Uuid,
    cap: Uuid,
    value: CapabilityValue,
    source: &str,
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
                    .map(|capability| {
                        (
                            device.metadata.protocol.clone(),
                            device.metadata.address.clone(),
                            capability.clone(),
                        )
                    })
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    if !integration.2.accepts(&value) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if integration.0.as_deref() == Some("zigbee") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.zigbee
            .command(address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native Zigbee command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("matter") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.matter
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native Matter command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("homekit") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.homekit
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native HomeKit command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("zwave") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.zwave
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Z-Wave command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("bluetooth_gatt") {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let key = bluetooth_gatt_command_key(address, &integration.2.kind);
        let target = s
            .bluetooth_gatt_commands
            .read()
            .await
            .get(&key)
            .cloned()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let bytes = encode_bluetooth_gatt_value(&value, &target.codec)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let write_type = if target
            .characteristic
            .properties
            .contains(CharPropFlags::WRITE)
        {
            WriteType::WithResponse
        } else {
            WriteType::WithoutResponse
        };
        target
            .peripheral
            .write(&target.characteristic, &bytes, write_type)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Bluetooth GATT command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("wake_on_lan") && integration.2.kind == CapabilityKind::Wake
    {
        if value != CapabilityValue::Text("press".into()) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let config = s.config.load().wake_on_lan.clone();
        let target = config
            .targets
            .iter()
            .find(|target| integrations::wake_on_lan::device_address(&target.mac) == address)
            .ok_or(StatusCode::NOT_FOUND)?;
        integrations::wake_on_lan::wake(target)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Wake-on-LAN command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("rest") {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let rest = s.config.load().rest.clone();
        let resource = rest
            .resources
            .iter()
            .find(|resource| integrations::rest::address(&resource.id) == address)
            .ok_or(StatusCode::NOT_FOUND)?;
        integrations::rest::command(resource, &integration.2.kind, &value, rest.timeout_seconds)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "REST capability command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if let Some(protocol) = integration.0.as_deref()
        && let Some(recipe) = crate::integration_recipes::find(protocol)
        && recipe
            .commands
            .iter()
            .any(|command| command.capability == integration.2.kind)
    {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let target = s
            .config
            .load()
            .services
            .recipe_targets
            .iter()
            .find(|target| {
                target.domain.trim() == protocol
                    && format!("service:{protocol}:{}", target.id) == address
            })
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?;
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .cookie_store(true)
            .build()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        integrations::recipe_monitor::command(&client, &target, &integration.2.kind, &value)
            .await
            .map_err(|error| {
                tracing::warn!(%error, protocol, "integration recipe command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("zigbee2mqtt") {
        let publisher = s
            .mqtt_client
            .read()
            .await
            .clone()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let name = integration
            .1
            .as_deref()
            .and_then(|address| address.strip_prefix("zigbee2mqtt:"))
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let (property, payload_value) = zigbee2mqtt_command(&integration.2.kind, &value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        publisher
            .client
            .publish(
                format!("{}/{name}/set", publisher.topic_prefix),
                QoS::AtLeastOnce,
                false,
                serde_json::to_vec(&serde_json::Value::Object(
                    [(property.to_owned(), payload_value)].into_iter().collect(),
                ))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            )
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("mqtt") {
        let publisher = s
            .mqtt_client
            .read()
            .await
            .clone()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let registry = s.mqtt_discovery.read().await;
        let entity = registry
            .values()
            .find(|entity| entity.address == address && entity.kind == integration.2.kind)
            .ok_or(StatusCode::NOT_FOUND)?;
        let topic = entity
            .command_topic_for(&value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let payload = entity
            .command_payload(&value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        publisher
            .client
            .publish(topic, QoS::AtLeastOnce, false, payload)
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if let Some(address) = integration.1.as_deref()
        && let Some((adapter, adapter_address)) = address.split_once(':')
    {
        let command = integrations::AdapterCommand {
            command_id: Uuid::new_v4(),
            adapter: adapter.into(),
            address: adapter_address.into(),
            capability: integration.2.kind,
            value: value.clone(),
            timestamp: Utc::now(),
        };
        s.adapter_tx
            .send(command)
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    apply_local_capability_command(s, id, cap, &integration.2.kind, value, source)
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
fn zigbee2mqtt_command(
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<(&'static str, serde_json::Value)> {
    match kind {
        CapabilityKind::Switch => Some((
            "state",
            serde_json::Value::String(if *value == CapabilityValue::Boolean(true) {
                "ON".into()
            } else {
                "OFF".into()
            }),
        )),
        CapabilityKind::Brightness => {
            let brightness = value.number()?.clamp(0.0, 100.0);
            Some(("brightness", serde_json::json!((brightness * 2.54).round())))
        }
        CapabilityKind::CoverPosition => Some((
            "position",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::CoverTilt => {
            Some(("tilt", serde_json::json!(value.number()?.clamp(0.0, 100.0))))
        }
        CapabilityKind::Lock => Some((
            "state",
            serde_json::json!(if value.boolean()? { "LOCK" } else { "UNLOCK" }),
        )),
        CapabilityKind::TargetTemperature => Some((
            "occupied_heating_setpoint",
            serde_json::json!(value.number()?),
        )),
        CapabilityKind::ColorTemperature => {
            Some(("color_temp", serde_json::json!(value.number()?)))
        }
        CapabilityKind::ColorHue => Some(("color_hue", serde_json::json!(value.number()?))),
        CapabilityKind::ColorSaturation => {
            Some(("color_saturation", serde_json::json!(value.number()?)))
        }
        CapabilityKind::HvacMode => Some(("system_mode", serde_json::json!(value))),
        CapabilityKind::FanPresetMode => Some(("fan_mode", serde_json::json!(value))),
        CapabilityKind::FanPercentage => Some((
            "percentage",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::FanOscillating => Some((
            "oscillation",
            serde_json::json!(if value.boolean()? { "ON" } else { "OFF" }),
        )),
        CapabilityKind::FanDirection => Some(("direction", serde_json::json!(value))),
        CapabilityKind::TargetHumidity => Some((
            "target_humidity",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::ValvePosition => Some((
            "valve_position",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::Effect => Some(("effect", serde_json::json!(value))),
        _ => None,
    }
}
async fn history(
    State(s): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> Json<Vec<HistoryPoint>> {
    let (duration, bucket_seconds) = history_range(q.range.as_deref());
    let cutoff = Utc::now() - duration;
    if let Some(pool) = &s.pool {
        let result = sqlx::query_as::<_, HistoryPoint>(
            "SELECT capability_id, to_timestamp(floor(extract(epoch from recorded_at) / $3) * $3) AS timestamp, avg(value)::double precision AS value FROM sensor_history WHERE recorded_at >= $2 AND ($1::uuid IS NULL OR capability_id = $1) GROUP BY capability_id, floor(extract(epoch from recorded_at) / $3) ORDER BY timestamp",
        )
        .bind(q.capability_id)
        .bind(cutoff)
        .bind(bucket_seconds as f64)
        .fetch_all(pool)
        .await;
        match result {
            Ok(points) => return Json(points),
            Err(error) => {
                tracing::warn!(%error, "database history query failed; using memory window")
            }
        }
    }
    let points = s
        .history
        .read()
        .await
        .iter()
        .filter(|point| {
            point.timestamp >= cutoff && q.capability_id.is_none_or(|id| id == point.capability_id)
        })
        .cloned()
        .collect::<Vec<_>>();
    Json(downsample_history(&points, bucket_seconds))
}

fn history_range(range: Option<&str>) -> (Duration, i64) {
    match range {
        Some("7d") => (Duration::days(7), 30 * 60),
        Some("30d") => (Duration::days(30), 2 * 60 * 60),
        Some("12m") => (Duration::days(365), 24 * 60 * 60),
        _ => (Duration::hours(24), 5 * 60),
    }
}

fn downsample_history(points: &[HistoryPoint], bucket_seconds: i64) -> Vec<HistoryPoint> {
    let mut buckets = std::collections::BTreeMap::<(Uuid, i64), (f64, usize)>::new();
    for point in points {
        let bucket = point.timestamp.timestamp().div_euclid(bucket_seconds) * bucket_seconds;
        let entry = buckets
            .entry((point.capability_id, bucket))
            .or_insert((0.0, 0));
        entry.0 += point.value;
        entry.1 += 1;
    }
    buckets
        .into_iter()
        .filter_map(|((capability_id, timestamp), (sum, count))| {
            chrono::DateTime::from_timestamp(timestamp, 0).map(|timestamp| HistoryPoint {
                capability_id,
                timestamp,
                value: sum / count as f64,
            })
        })
        .collect()
}
async fn scenes(State(s): State<AppState>) -> Json<Vec<Scene>> {
    Json(s.scenes.read().await.clone())
}
async fn create_scene(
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
async fn update_scene(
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
async fn delete_scene(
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
async fn automations(State(s): State<AppState>) -> Json<Vec<Automation>> {
    Json(s.automations.read().await.clone())
}
async fn create_automation(
    State(s): State<AppState>,
    Json(input): Json<AutomationInput>,
) -> Result<(StatusCode, Json<Automation>), StatusCode> {
    validate_automation(&s, &input).await?;
    let automation = automation_from_input(input);
    s.automations.write().await.push(automation.clone());
    Ok((StatusCode::CREATED, Json(automation)))
}
async fn update_automation(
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
async fn delete_automation(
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
async fn automation_runs(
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
async fn notifications(State(s): State<AppState>) -> Json<Vec<Notification>> {
    Json(s.notifications.read().await.iter().cloned().collect())
}
async fn activity(State(s): State<AppState>) -> Json<Vec<ActivityEntry>> {
    Json(s.activity.read().await.iter().cloned().collect())
}
async fn context(State(s): State<AppState>) -> Json<HouseholdContext> {
    Json(s.context.read().await.clone())
}
async fn schedules(State(s): State<AppState>) -> Json<Vec<config::ScheduleConfig>> {
    Json(s.config.load().schedules.clone())
}
async fn calendar(State(s): State<AppState>) -> Json<Vec<CalendarEvent>> {
    let mut events = s.calendar.read().await.clone();
    events.sort_by_key(|event| event.start);
    Json(events)
}
async fn create_calendar_event(
    State(s): State<AppState>,
    Json(input): Json<CalendarEventInput>,
) -> Result<(StatusCode, Json<CalendarEvent>), StatusCode> {
    let event = calendar_event_from_input(Uuid::new_v4(), input)?;
    s.calendar.write().await.push(event.clone());
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok((StatusCode::CREATED, Json(event)))
}
async fn update_calendar_event(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CalendarEventInput>,
) -> Result<Json<CalendarEvent>, StatusCode> {
    let next = calendar_event_from_input(id, input)?;
    let mut events = s.calendar.write().await;
    let event = events
        .iter_mut()
        .find(|event| event.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    *event = next.clone();
    drop(events);
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok(Json(next))
}
async fn delete_calendar_event(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut events = s.calendar.write().await;
    let before = events.len();
    events.retain(|event| event.id != id);
    if events.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(events);
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok(StatusCode::NO_CONTENT)
}
fn calendar_event_from_input(
    id: Uuid,
    input: CalendarEventInput,
) -> Result<CalendarEvent, StatusCode> {
    let title = valid_structure_name(&input.title)?;
    if input.end <= input.start
        || input
            .location
            .as_ref()
            .is_some_and(|value| value.len() > 200)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(CalendarEvent {
        id,
        title: title.into(),
        start: input.start,
        end: input.end,
        all_day: input.all_day,
        location: input.location.filter(|value| !value.trim().is_empty()),
    })
}
async fn todos(State(s): State<AppState>) -> Json<Vec<TodoItem>> {
    Json(s.todos.read().await.clone())
}
async fn create_todo(
    State(s): State<AppState>,
    Json(input): Json<TodoInput>,
) -> Result<(StatusCode, Json<TodoItem>), StatusCode> {
    let todo = todo_from_input(Uuid::new_v4(), input)?;
    s.todos.write().await.push(todo.clone());
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok((StatusCode::CREATED, Json(todo)))
}
async fn update_todo(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<TodoInput>,
) -> Result<Json<TodoItem>, StatusCode> {
    let next = todo_from_input(id, input)?;
    let mut todos = s.todos.write().await;
    let todo = todos
        .iter_mut()
        .find(|todo| todo.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    *todo = next.clone();
    drop(todos);
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok(Json(next))
}
async fn delete_todo(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut todos = s.todos.write().await;
    let before = todos.len();
    todos.retain(|todo| todo.id != id);
    if todos.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(todos);
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok(StatusCode::NO_CONTENT)
}
fn todo_from_input(id: Uuid, input: TodoInput) -> Result<TodoItem, StatusCode> {
    Ok(TodoItem {
        id,
        title: valid_structure_name(&input.title)?.into(),
        completed: input.completed,
        due: input.due,
    })
}
async fn conversation(
    State(s): State<AppState>,
    Json(input): Json<ConversationInput>,
) -> Result<Json<ConversationResponse>, StatusCode> {
    let text = input.text.trim();
    if text.is_empty() || text.len() > 500 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let normalised = text.to_ascii_lowercase();
    if let Some(title) = normalised
        .strip_prefix("add ")
        .and_then(|value| value.strip_suffix(" to my todo list"))
        .or_else(|| normalised.strip_prefix("remember to "))
    {
        let title = title.trim();
        if title.is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let todo = TodoItem {
            id: Uuid::new_v4(),
            title: title.into(),
            completed: false,
            due: None,
        };
        s.todos.write().await.push(todo);
        let _ = s.tx.send(RealtimeEvent::TodosChanged);
        return Ok(Json(ConversationResponse {
            speech: format!("I added {title} to your to-do list."),
            action: Some("todo_created".into()),
        }));
    }
    if normalised.contains("what") && normalised.contains("temperature") {
        let home = s.home.read().await;
        if let Some((room, value, unit)) = home.rooms.iter().find_map(|room| {
            normalised
                .contains(&room.name.to_ascii_lowercase())
                .then(|| {
                    room.devices
                        .iter()
                        .flat_map(|device| &device.capabilities)
                        .find(|capability| matches!(capability.kind, CapabilityKind::Temperature))
                        .and_then(|capability| {
                            capability.value.number().map(|value| {
                                (
                                    room.name.clone(),
                                    value,
                                    capability.unit.clone().unwrap_or_else(|| "°C".into()),
                                )
                            })
                        })
                })
                .flatten()
        }) {
            return Ok(Json(ConversationResponse {
                speech: format!("{room} is {value:.1}{unit}."),
                action: Some("state_queried".into()),
            }));
        }
    }
    if normalised.contains("next calendar") || normalised.contains("next event") {
        let now = Utc::now();
        let event = s
            .calendar
            .read()
            .await
            .iter()
            .filter(|event| event.end >= now)
            .min_by_key(|event| event.start)
            .cloned();
        let speech = event.map_or_else(
            || "There are no upcoming calendar events.".into(),
            |event| {
                format!(
                    "Your next event is {} at {}.",
                    event.title,
                    event.start.format("%A at %H:%M")
                )
            },
        );
        return Ok(Json(ConversationResponse {
            speech,
            action: Some("calendar_queried".into()),
        }));
    }
    if let Some(scene) = s
        .scenes
        .read()
        .await
        .iter()
        .find(|scene| normalised.contains(&scene.name.to_ascii_lowercase()))
        .cloned()
    {
        activate_scene(State(s.clone()), Path(scene.id)).await?;
        return Ok(Json(ConversationResponse {
            speech: format!("I activated {}.", scene.name),
            action: Some("scene_activated".into()),
        }));
    }
    let desired = if normalised.starts_with("turn on ") {
        Some(true)
    } else if normalised.starts_with("turn off ") {
        Some(false)
    } else {
        None
    };
    if let Some(desired) = desired {
        let target = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find_map(|device| {
                    normalised
                        .contains(&device.name.to_ascii_lowercase())
                        .then(|| {
                            device
                                .capabilities
                                .iter()
                                .find(|capability| {
                                    capability.writable
                                        && matches!(capability.value, CapabilityValue::Boolean(_))
                                })
                                .map(|capability| (device.id, capability.id, device.name.clone()))
                        })
                        .flatten()
                })
        };
        if let Some((device_id, capability_id, name)) = target {
            command(
                State(s.clone()),
                Path((device_id, capability_id)),
                Json(Command {
                    value: CapabilityValue::Boolean(desired),
                }),
            )
            .await?;
            return Ok(Json(ConversationResponse {
                speech: format!("I turned {} {name}.", if desired { "on" } else { "off" }),
                action: Some("device_command".into()),
            }));
        }
    }
    Ok(Json(ConversationResponse {
        speech: "I couldn't match that to a home, scene, device, calendar, or to-do action yet."
            .into(),
        action: None,
    }))
}
async fn weather(
    State(s): State<AppState>,
    Query(query): Query<WeatherQuery>,
) -> Result<Json<WeatherForecast>, StatusCode> {
    let hours = query.hours.unwrap_or(48);
    if !(1..=168).contains(&hours) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let forecast = s
        .weather_forecast
        .read()
        .await
        .clone()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(WeatherForecast {
        generated_at: forecast.generated_at,
        unit: forecast.unit,
        points: forecast.points.into_iter().take(hours).collect(),
    }))
}
async fn discovered_devices(
    State(s): State<AppState>,
) -> Json<Vec<integrations::DiscoveredDevice>> {
    Json(s.discoveries.read().await.iter().cloned().collect())
}
async fn claim_discovered_device(
    State(s): State<AppState>,
    Json(input): Json<ClaimDeviceInput>,
) -> Result<(StatusCode, Json<Device>), StatusCode> {
    let discovery = {
        let discoveries = s.discoveries.read().await;
        discoveries
            .iter()
            .find(|device| device.address == input.address)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| discovery.name.trim());
    if name.is_empty() || name.len() > 80 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    if home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.metadata.address.as_deref() == Some(&input.address))
    {
        return Err(StatusCode::CONFLICT);
    }
    let room = home
        .rooms
        .iter_mut()
        .find(|room| room.id == input.room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device_id = Uuid::new_v4();
    let protocol = discovery.protocol.clone();
    let manufacturer = discovery.manufacturer.clone();
    let model = discovery.model.clone();
    let device = Device {
        id: device_id,
        room_id: room.id,
        name: name.into(),
        available: true,
        capabilities: discovery
            .observations
            .into_iter()
            .map(|observation| {
                let state_class = observation
                    .value
                    .number()
                    .map(|_| CapabilityStateClass::Measurement);
                Capability {
                    id: Uuid::new_v4(),
                    name: observation
                        .name
                        .unwrap_or_else(|| capability_display_name(&observation.kind)),
                    kind: observation.kind,
                    writable: observation.writable,
                    unit: observation.unit,
                    value: observation.value,
                    state_class,
                    options: observation.options,
                    constraints: None,
                }
            })
            .collect(),
        metadata: DeviceMetadata {
            protocol: Some(protocol.clone()),
            integration: Some(protocol),
            address: Some(input.address.clone()),
            manufacturer,
            model,
            last_seen: Some(discovery.last_seen),
            energy_role: (discovery.protocol == "unifi").then_some(EnergyRole::Load),
            helper: None,
        },
    };
    room.devices.push(device.clone());
    drop(home);
    s.discoveries
        .write()
        .await
        .retain(|discovered| discovered.address != input.address);
    persist_device_timeline(
        &s,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id: device.id,
            event_type: "device_added".into(),
            capability_id: None,
            capability_name: None,
            value: None,
            source: device
                .metadata
                .integration
                .clone()
                .unwrap_or_else(|| "native_discovery".into()),
            timestamp: Utc::now(),
        },
    )
    .await;
    let _ = s.tx.send(RealtimeEvent::DeviceAdded {
        device: Box::new(device.clone()),
    });
    Ok((StatusCode::CREATED, Json(device)))
}

fn capability_display_name(kind: &CapabilityKind) -> String {
    let value = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "sensor".into());
    value
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
async fn set_mode(
    State(s): State<AppState>,
    Json(command): Json<ModeCommand>,
) -> Result<Json<HouseholdContext>, StatusCode> {
    let minutes = command.duration_minutes.unwrap_or(match command.mode {
        HouseholdMode::Holiday => 10_080,
        _ => 120,
    });
    if !(1..=43_200).contains(&minutes) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let current = s.context.read().await.clone();
    transition_mode(
        &s,
        command.mode,
        "You set a temporary household mode.".into(),
        Some(Utc::now() + Duration::minutes(minutes)),
        current.occupied_rooms,
        current.people,
    )
    .await;
    Ok(Json(s.context.read().await.clone()))
}
async fn read_notification(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut items = s.notifications.write().await;
    let item = items
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    item.read = true;
    Ok(StatusCode::NO_CONTENT)
}
async fn validate_automation(s: &AppState, input: &AutomationInput) -> Result<(), StatusCode> {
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
    let capability_ids = capabilities.keys().copied().collect::<HashSet<_>>();
    let room_ids = home
        .rooms
        .iter()
        .map(|room| room.id)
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
    let actions_valid = input
        .actions
        .iter()
        .all(|action| automation_action_is_valid(action, &capabilities, &room_ids, &scene_ids, 0));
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
        } => capabilities
            .get(capability_id)
            .is_some_and(|capability| capability.writable && capability.accepts(value)),
        AutomationAction::ActivateScene { scene_id } => scene_ids.contains(scene_id),
        AutomationAction::ActivateSceneWithRestore {
            scene_id,
            restore_key,
        } => scene_ids.contains(scene_id) && valid_restore_key(restore_key),
        AutomationAction::RestoreScene { restore_key } => valid_restore_key(restore_key),
        AutomationAction::ControlMedia { device_name, .. } => device_name
            .as_ref()
            .is_none_or(|name| !name.trim().is_empty()),
        AutomationAction::CreateNotification { message }
        | AutomationAction::LogEvent { message } => !message.trim().is_empty(),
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
        } => {
            automation_condition_is_valid(condition, capabilities, room_ids)
                && !then_actions.is_empty()
                && then_actions.len() + else_actions.len() <= 128
                && then_actions.iter().chain(else_actions).all(|nested| {
                    automation_action_is_valid(nested, capabilities, room_ids, scene_ids, depth + 1)
                })
        }
    }
}
async fn activate_scene(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    execute_scene(&s, id, "A household scene was requested.").await?;
    Ok(StatusCode::ACCEPTED)
}
async fn execute_scene(s: &AppState, id: Uuid, reason: &str) -> Result<(), StatusCode> {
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

fn valid_restore_key(key: &str) -> bool {
    let trimmed = key.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 64
        && trimmed
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

async fn execute_scene_with_restore(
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

async fn restore_scene_point(s: &AppState, restore_key: &str) -> Result<(), StatusCode> {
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

async fn execute_media_automation_action(
    s: &AppState,
    device_name: Option<&str>,
    command: &MediaControlAction,
) -> Result<(), StatusCode> {
    let session = s
        .media
        .read()
        .await
        .sessions
        .iter()
        .find(|session| {
            session.supports_remote_control
                && session.state != MediaPlaybackState::Stopped
                && device_name
                    .is_none_or(|expected| expected.eq_ignore_ascii_case(&session.device_name))
        })
        .cloned();
    let Some(session) = session else {
        return Ok(());
    };
    let command = match command {
        MediaControlAction::Pause => MediaCommand::Pause,
        MediaControlAction::Resume => MediaCommand::Resume,
        MediaControlAction::Stop => MediaCommand::Stop,
    };
    media_session_command(State(s.clone()), Path(session.id), Json(command))
        .await
        .map(|_| ())
}
async fn run_automation(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let a = s
        .automations
        .read()
        .await
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !conditions_match(&s, &a.conditions).await {
        return Err(StatusCode::CONFLICT);
    }
    tokio::spawn(async move {
        dispatch_automation(&s, &a, "manual", "You asked Haven to run it now.").await;
    });
    Ok(StatusCode::ACCEPTED)
}

async fn dispatch_automation(s: &AppState, a: &Automation, trigger: &str, reason: &str) {
    let run_token = Uuid::new_v4();
    let run_lock = {
        let mut locks = s.automation_run_locks.lock().await;
        locks
            .entry(a.id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    };
    match a.policy.execution_mode {
        AutomationExecutionMode::Single => {
            let mut active = s.automation_run_tokens.lock().await;
            if active.contains_key(&a.id) {
                drop(active);
                record_run(
                    s,
                    a,
                    AutomationRunCompletion {
                        id: Uuid::new_v4(),
                        trigger: trigger.into(),
                        started_at: Utc::now(),
                        actions_executed: 0,
                        errors: vec!["another run is already active".into()],
                        status_override: Some("skipped"),
                    },
                )
                .await;
                return;
            }
            active.insert(a.id, run_token);
        }
        AutomationExecutionMode::Restart => {
            s.automation_run_tokens.lock().await.insert(a.id, run_token);
        }
        AutomationExecutionMode::Queued => {}
    }

    let pending = storage::PendingAutomationExecution {
        id: run_token,
        automation: a.clone(),
        trigger: trigger.into(),
        reason: reason.into(),
        started_at: Utc::now(),
        next_action_index: 0,
        resume_at: None,
        actions_executed: 0,
        errors: Vec::new(),
    };
    upsert_pending_automation(s, pending.clone()).await;
    record_run_started(
        s,
        &pending,
        if a.policy.execution_mode == AutomationExecutionMode::Queued {
            "queued"
        } else {
            "running"
        },
    )
    .await;
    persist_platform_now(s).await;

    let _run_guard = run_lock.lock().await;
    if a.policy.execution_mode == AutomationExecutionMode::Queued {
        s.automation_run_tokens.lock().await.insert(a.id, run_token);
        record_run_started(s, &pending, "running").await;
    } else if !automation_run_is_current(s, a.id, run_token).await {
        record_run(
            s,
            a,
            AutomationRunCompletion {
                id: run_token,
                trigger: trigger.into(),
                started_at: Utc::now(),
                actions_executed: 0,
                errors: vec!["a newer run replaced this one".into()],
                status_override: Some("cancelled"),
            },
        )
        .await;
        remove_pending_automation(s, run_token).await;
        persist_platform_now(s).await;
        return;
    }

    execute_automation_run(s, pending, run_token).await;
    let mut active = s.automation_run_tokens.lock().await;
    if active.get(&a.id) == Some(&run_token) {
        active.remove(&a.id);
    }
}

async fn execute_automation_run(
    s: &AppState,
    mut pending: storage::PendingAutomationExecution,
    run_token: Uuid,
) {
    let automation = pending.automation.clone();
    let elapsed_seconds = (Utc::now() - pending.started_at).num_seconds().max(0) as u64;
    let remaining_runtime = automation
        .policy
        .max_runtime_seconds
        .saturating_sub(elapsed_seconds);
    let deadline = Instant::now() + std::time::Duration::from_secs(remaining_runtime);
    if let Some(current) = s
        .automations
        .write()
        .await
        .iter_mut()
        .find(|current| current.id == automation.id)
    {
        current.last_run = Some(pending.started_at);
    }
    let mut status_override = None;
    while pending.next_action_index < automation.actions.len() {
        let index = pending.next_action_index;
        if !automation_run_is_current(s, automation.id, run_token).await {
            pending.errors.push("a newer run replaced this one".into());
            status_override = Some("cancelled");
            break;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            pending.errors.push("maximum runtime expired".into());
            status_override = Some("timed_out");
            break;
        }
        let action = automation.actions[index].clone();
        if pending.resume_at.is_none() {
            pending.resume_at = match &action {
                AutomationAction::Delay { seconds } => {
                    Some(Utc::now() + Duration::seconds(*seconds as i64))
                }
                AutomationAction::WaitUntil {
                    timeout_seconds, ..
                } => Some(Utc::now() + Duration::seconds(*timeout_seconds as i64)),
                _ => None,
            };
            upsert_pending_automation(s, pending.clone()).await;
            persist_platform_now(s).await;
        }
        let effective_action = action_with_remaining_deadline(&action, pending.resume_at);
        let result = tokio::time::timeout(
            remaining,
            execute_action_with_retry(
                s,
                &automation,
                &effective_action,
                &pending.reason,
                run_token,
            ),
        )
        .await;
        match result {
            Ok(Ok(())) => {
                pending.actions_executed += 1;
                pending.next_action_index += 1;
                pending.resume_at = None;
            }
            Ok(Err(AutomationActionError::Cancelled)) => {
                pending.errors.push("a newer run replaced this one".into());
                status_override = Some("cancelled");
            }
            Ok(Err(AutomationActionError::Failed(status))) => {
                pending
                    .errors
                    .push(format!("action {} failed with {status}", index + 1));
                pending.next_action_index += 1;
                pending.resume_at = None;
            }
            Err(_) => {
                pending
                    .errors
                    .push(format!("action {} exceeded the maximum runtime", index + 1));
                status_override = Some("timed_out");
            }
        }
        upsert_pending_automation(s, pending.clone()).await;
        persist_platform_now(s).await;
        if status_override.is_some() {
            break;
        }
    }
    let _ = s.tx.send(RealtimeEvent::AutomationTriggered {
        automation_id: automation.id,
        name: automation.name.clone(),
    });
    let outcome = if pending.errors.is_empty() {
        format!(
            "Haven completed {} configured actions.",
            pending.actions_executed
        )
    } else {
        format!(
            "Haven completed {} actions; {} failed safely.",
            pending.actions_executed,
            pending.errors.len()
        )
    };
    record_activity(
        s,
        "automation",
        format!("{} ran", automation.name),
        pending.reason.clone(),
        outcome,
    )
    .await;
    record_run(
        s,
        &automation,
        AutomationRunCompletion {
            id: pending.id,
            trigger: pending.trigger.clone(),
            started_at: pending.started_at,
            actions_executed: pending.actions_executed,
            errors: pending.errors,
            status_override,
        },
    )
    .await;
    remove_pending_automation(s, pending.id).await;
    persist_platform_now(s).await;
}

fn action_with_remaining_deadline(
    action: &AutomationAction,
    resume_at: Option<chrono::DateTime<Utc>>,
) -> AutomationAction {
    let Some(resume_at) = resume_at else {
        return action.clone();
    };
    let milliseconds = (resume_at - Utc::now()).num_milliseconds().max(0) as u64;
    let seconds = milliseconds.div_ceil(1_000);
    match action {
        AutomationAction::Delay { .. } => AutomationAction::Delay { seconds },
        AutomationAction::WaitUntil { condition, .. } => AutomationAction::WaitUntil {
            condition: condition.clone(),
            timeout_seconds: seconds.max(1),
        },
        _ => action.clone(),
    }
}

enum AutomationActionError {
    Failed(StatusCode),
    Cancelled,
}

async fn execute_action_with_retry(
    s: &AppState,
    automation: &Automation,
    action: &AutomationAction,
    reason: &str,
    run_token: Uuid,
) -> Result<(), AutomationActionError> {
    let attempts = if matches!(
        action,
        AutomationAction::Choose { .. } | AutomationAction::WaitUntil { .. }
    ) {
        0
    } else {
        automation.policy.retry_attempts
    };
    for attempt in 0..=attempts {
        match execute_action_once(s, automation, action, reason, run_token).await {
            Ok(()) => return Ok(()),
            Err(AutomationActionError::Cancelled) => {
                return Err(AutomationActionError::Cancelled);
            }
            Err(error @ AutomationActionError::Failed(_)) if attempt == attempts => {
                return Err(error);
            }
            Err(AutomationActionError::Failed(_)) => {
                cancellable_automation_sleep(
                    s,
                    automation.id,
                    run_token,
                    automation.policy.retry_delay_seconds,
                )
                .await?;
            }
        }
    }
    Ok(())
}

fn execute_action_once<'a>(
    s: &'a AppState,
    automation: &'a Automation,
    action: &'a AutomationAction,
    reason: &'a str,
    run_token: Uuid,
) -> BoxFuture<'a, Result<(), AutomationActionError>> {
    Box::pin(async move {
        let result = match action {
            AutomationAction::SetCapability {
                device_id,
                capability_id,
                value,
            } => dispatch_capability_command(
                s,
                *device_id,
                *capability_id,
                value.clone(),
                "automation",
            )
            .await
            .map(|_| ()),
            AutomationAction::ActivateScene { scene_id } => {
                execute_scene(s, *scene_id, "An automation activated this scene.").await
            }
            AutomationAction::ActivateSceneWithRestore {
                scene_id,
                restore_key,
            } => execute_scene_with_restore(s, *scene_id, restore_key).await,
            AutomationAction::RestoreScene { restore_key } => {
                restore_scene_point(s, restore_key).await
            }
            AutomationAction::ControlMedia {
                device_name,
                command,
            } => execute_media_automation_action(s, device_name.as_deref(), command).await,
            AutomationAction::CreateNotification { message } => {
                create_notification(s, message.clone()).await;
                Ok(())
            }
            AutomationAction::Delay { seconds } => {
                return cancellable_automation_sleep(s, automation.id, run_token, *seconds).await;
            }
            AutomationAction::WaitUntil {
                condition,
                timeout_seconds,
            } => {
                let deadline = Instant::now() + std::time::Duration::from_secs(*timeout_seconds);
                loop {
                    if conditions_match(s, std::slice::from_ref(condition)).await {
                        return Ok(());
                    }
                    if Instant::now() >= deadline {
                        return Err(AutomationActionError::Failed(StatusCode::REQUEST_TIMEOUT));
                    }
                    cancellable_automation_sleep(s, automation.id, run_token, 1).await?;
                }
            }
            AutomationAction::Choose {
                condition,
                then_actions,
                else_actions,
            } => {
                let selected = if conditions_match(s, std::slice::from_ref(condition)).await {
                    then_actions
                } else {
                    else_actions
                };
                for nested in selected {
                    execute_action_with_retry(s, automation, nested, reason, run_token).await?;
                }
                return Ok(());
            }
            AutomationAction::LogEvent { message } => {
                record_activity(
                    s,
                    "automation",
                    automation.name.clone(),
                    reason.into(),
                    message.clone(),
                )
                .await;
                Ok(())
            }
        };
        result.map_err(AutomationActionError::Failed)
    })
}

async fn automation_run_is_current(s: &AppState, automation_id: Uuid, run_token: Uuid) -> bool {
    s.automation_run_tokens.lock().await.get(&automation_id) == Some(&run_token)
}

async fn cancellable_automation_sleep(
    s: &AppState,
    automation_id: Uuid,
    run_token: Uuid,
    seconds: u64,
) -> Result<(), AutomationActionError> {
    let deadline = Instant::now() + std::time::Duration::from_secs(seconds);
    loop {
        if !automation_run_is_current(s, automation_id, run_token).await {
            return Err(AutomationActionError::Cancelled);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        tokio::time::sleep(remaining.min(std::time::Duration::from_millis(500))).await;
    }
}
async fn record_run(s: &AppState, a: &Automation, completion: AutomationRunCompletion) {
    let run = AutomationRun {
        id: completion.id,
        automation_id: a.id,
        status: if let Some(status) = completion.status_override {
            status.into()
        } else if completion.errors.is_empty() {
            "succeeded".into()
        } else if completion.actions_executed > 0 {
            "partially_succeeded".into()
        } else {
            "failed".into()
        },
        trigger: completion.trigger,
        started_at: completion.started_at,
        finished_at: Utc::now(),
        actions_executed: completion.actions_executed,
        error: (!completion.errors.is_empty()).then(|| completion.errors.join("; ")),
    };
    let status = run.status.clone();
    let mut runs = s.runs.write().await;
    if let Some(current) = runs.iter_mut().find(|current| current.id == completion.id) {
        *current = run;
    } else {
        if runs.len() >= 500 {
            runs.pop_back();
        }
        runs.push_front(run);
    }
    drop(runs);
    let _ = s.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: a.id,
        run_id: completion.id,
        status,
    });
}

async fn record_run_started(
    s: &AppState,
    pending: &storage::PendingAutomationExecution,
    status: &str,
) {
    let mut runs = s.runs.write().await;
    let run = AutomationRun {
        id: pending.id,
        automation_id: pending.automation.id,
        status: status.into(),
        trigger: pending.trigger.clone(),
        started_at: pending.started_at,
        finished_at: Utc::now(),
        actions_executed: pending.actions_executed,
        error: None,
    };
    if let Some(current) = runs.iter_mut().find(|current| current.id == pending.id) {
        *current = run;
    } else {
        if runs.len() >= 500 {
            runs.pop_back();
        }
        runs.push_front(run);
    }
    drop(runs);
    let _ = s.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: pending.automation.id,
        run_id: pending.id,
        status: status.into(),
    });
}

async fn upsert_pending_automation(s: &AppState, pending: storage::PendingAutomationExecution) {
    let mut executions = s.pending_automations.write().await;
    if let Some(current) = executions
        .iter_mut()
        .find(|current| current.id == pending.id)
    {
        *current = pending;
    } else {
        executions.push_back(pending);
    }
}

async fn remove_pending_automation(s: &AppState, run_id: Uuid) {
    s.pending_automations
        .write()
        .await
        .retain(|execution| execution.id != run_id);
}

async fn persist_platform_now(s: &AppState) {
    let Some(pool) = &s.pool else {
        return;
    };
    let snapshot = platform_snapshot(s).await;
    if let Err(error) = storage::save(pool, &snapshot).await {
        tracing::warn!(%error, "automation checkpoint failed");
    }
}

async fn resume_pending_automations(s: AppState) {
    let mut grouped = HashMap::<Uuid, Vec<storage::PendingAutomationExecution>>::new();
    for execution in s.pending_automations.read().await.iter().cloned() {
        grouped
            .entry(execution.automation.id)
            .or_default()
            .push(execution);
    }
    for mut executions in grouped.into_values() {
        executions.sort_by_key(|execution| execution.started_at);
        let mode = executions
            .last()
            .map(|execution| execution.automation.policy.execution_mode.clone());
        match mode {
            Some(AutomationExecutionMode::Queued) => {
                let state = s.clone();
                tokio::spawn(async move {
                    for execution in executions {
                        resume_pending_automation(&state, execution).await;
                    }
                });
            }
            Some(AutomationExecutionMode::Restart) => {
                if let Some(latest) = executions.pop() {
                    for superseded in executions {
                        record_run(
                            &s,
                            &superseded.automation,
                            AutomationRunCompletion {
                                id: superseded.id,
                                trigger: superseded.trigger,
                                started_at: superseded.started_at,
                                actions_executed: superseded.actions_executed,
                                errors: vec!["a newer run replaced this one during restart".into()],
                                status_override: Some("cancelled"),
                            },
                        )
                        .await;
                        remove_pending_automation(&s, superseded.id).await;
                    }
                    let state = s.clone();
                    tokio::spawn(async move {
                        resume_pending_automation(&state, latest).await;
                    });
                }
            }
            Some(AutomationExecutionMode::Single) => {
                if let Some(first) = executions.first().cloned() {
                    for duplicate in executions.into_iter().skip(1) {
                        record_run(
                            &s,
                            &duplicate.automation,
                            AutomationRunCompletion {
                                id: duplicate.id,
                                trigger: duplicate.trigger,
                                started_at: duplicate.started_at,
                                actions_executed: duplicate.actions_executed,
                                errors: vec![
                                    "another run was already active during restart".into(),
                                ],
                                status_override: Some("skipped"),
                            },
                        )
                        .await;
                        remove_pending_automation(&s, duplicate.id).await;
                    }
                    let state = s.clone();
                    tokio::spawn(async move {
                        resume_pending_automation(&state, first).await;
                    });
                }
            }
            None => {}
        }
    }
    persist_platform_now(&s).await;
}

async fn resume_pending_automation(s: &AppState, pending: storage::PendingAutomationExecution) {
    let automation_id = pending.automation.id;
    let run_token = pending.id;
    let run_lock = {
        let mut locks = s.automation_run_locks.lock().await;
        locks
            .entry(automation_id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    };
    let _run_guard = run_lock.lock().await;
    s.automation_run_tokens
        .lock()
        .await
        .insert(automation_id, run_token);
    record_run_started(s, &pending, "running").await;
    execute_automation_run(s, pending, run_token).await;
    let mut active = s.automation_run_tokens.lock().await;
    if active.get(&automation_id) == Some(&run_token) {
        active.remove(&automation_id);
    }
}
async fn create_notification(s: &AppState, message: String) {
    store_internal_notification(s, &message).await;
    let state = s.clone();
    tokio::spawn(async move {
        let _ = deliver_external_notification(&state, &message).await;
    });
}

async fn store_internal_notification(s: &AppState, message: &str) {
    let item = Notification {
        id: Uuid::new_v4(),
        message: message.into(),
        read: false,
        created_at: Utc::now(),
    };
    let id = item.id;
    let timestamp = item.created_at;
    let mut items = s.notifications.write().await;
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(item);
    drop(items);
    let _ = s.tx.send(RealtimeEvent::AlertCreated {
        id,
        message: message.into(),
        timestamp,
    });
}

async fn test_notification_delivery(State(s): State<AppState>) -> Result<StatusCode, StatusCode> {
    let notifications = s.config.load().notifications.clone();
    if !notifications.brrr.enabled
        && !notifications
            .providers
            .iter()
            .any(|provider| provider.enabled)
    {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let message = "Haven notifications are connected.";
    store_internal_notification(&s, message).await;
    deliver_external_notification(&s, message)
        .await
        .map(|()| StatusCode::OK)
        .map_err(|_| StatusCode::BAD_GATEWAY)
}

fn notification_delivery_snapshot(
    config: &Config,
    config_writable: bool,
) -> NotificationDeliverySettings {
    let brrr = &config.notifications.brrr;
    NotificationDeliverySettings {
        config_writable,
        enabled: brrr.enabled,
        webhook_configured: !brrr.webhook_key.trim().is_empty(),
        title: brrr.title.clone(),
        sound: brrr.sound.clone(),
        interruption_level: brrr.interruption_level.clone(),
        quiet_hours_interruption_level: brrr.quiet_hours_interruption_level.clone(),
        critical_volume: brrr.critical_volume,
        max_attempts: brrr.max_attempts,
        retry_seconds: brrr.retry_seconds,
        expiration_minutes: brrr.expiration_minutes,
    }
}

async fn notification_delivery_settings(
    State(state): State<AppState>,
) -> Json<NotificationDeliverySettings> {
    let config = state.config.load();
    Json(notification_delivery_snapshot(
        &config,
        state.config_path.is_some(),
    ))
}

async fn update_notification_delivery_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateNotificationDeliveryInput>,
) -> Result<Json<NotificationDeliverySettings>, (StatusCode, String)> {
    if input.title.trim().is_empty()
        || input.title.len() > 80
        || input.sound.trim().is_empty()
        || input.sound.len() > 80
        || input
            .webhook_key
            .as_ref()
            .is_some_and(|key| key.len() > 512)
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Notification title, sound, or webhook key is invalid.".into(),
        ));
    }
    let _guard = state.config_write_lock.lock().await;
    let path = state.config_path.as_ref().cloned().ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing notification delivery."
                .into(),
        )
    })?;
    let mut next = (*state.config.load_full()).clone();
    let brrr = &mut next.notifications.brrr;
    brrr.enabled = input.enabled;
    if input.clear_webhook {
        brrr.webhook_key.clear();
    } else if let Some(key) = input.webhook_key {
        brrr.webhook_key = key.trim().to_owned();
    }
    brrr.title = input.title.trim().to_owned();
    brrr.sound = input.sound.trim().to_owned();
    brrr.interruption_level = input.interruption_level;
    brrr.quiet_hours_interruption_level = input.quiet_hours_interruption_level;
    brrr.critical_volume = input.critical_volume;
    brrr.max_attempts = input.max_attempts;
    brrr.retry_seconds = input.retry_seconds;
    brrr.expiration_minutes = input.expiration_minutes;
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<Config, anyhow::Error>(next)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "notification delivery configuration updated");
    Ok(Json(notification_delivery_snapshot(&saved, true)))
}

#[derive(Serialize)]
struct BrrrNotification<'a> {
    title: &'a str,
    message: &'a str,
    thread_id: &'static str,
    sound: &'a str,
    interruption_level: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    volume: Option<f64>,
    expiration_date: String,
}

async fn deliver_external_notification(s: &AppState, message: &str) -> Result<(), String> {
    let notifications = s.config.load().notifications.clone();
    let configured = usize::from(notifications.brrr.enabled)
        + notifications
            .providers
            .iter()
            .filter(|provider| provider.enabled)
            .count();
    if configured == 0 {
        return Ok(());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|error| error.to_string())?;
    let mut delivered = 0_usize;
    let mut errors = Vec::new();

    if notifications.brrr.enabled {
        match deliver_brrr_notification(s, &client, &notifications.brrr, message).await {
            Ok((attempt, interruption_level)) => {
                delivered += 1;
                record_activity(
                    s,
                    "notification",
                    "Alert delivered".into(),
                    format!("Routed as {interruption_level} through brrr."),
                    if attempt == 1 {
                        "Delivered on the first attempt.".into()
                    } else {
                        format!("Delivered after {attempt} attempts.")
                    },
                )
                .await;
            }
            Err(error) => errors.push(format!("brrr: {error}")),
        }
    }

    for provider in notifications
        .providers
        .iter()
        .filter(|provider| provider.enabled)
    {
        let domain = integrations::notifications::provider_domain(provider.kind);
        match integrations::notifications::send(
            &client,
            provider,
            &notifications.brrr.title,
            message,
        )
        .await
        {
            Ok(()) => {
                delivered += 1;
                record_activity(
                    s,
                    "notification",
                    "Alert delivered".into(),
                    format!("Routed through {domain}."),
                    format!("Provider route {} confirmed delivery.", provider.id),
                )
                .await;
            }
            Err(error) => {
                tracing::warn!(provider_id = %provider.id, domain, error = %error, "notification provider delivery failed");
                errors.push(format!("{domain} ({}): {error}", provider.id));
            }
        }
    }

    if delivered > 0 {
        return Ok(());
    }

    let last_error = errors.join("; ");
    tracing::warn!(error = %last_error, "all external notification deliveries failed");
    record_activity(
        s,
        "notification",
        "Alert stayed in Haven".into(),
        "External delivery could not be confirmed.".into(),
        "Haven kept the alert locally and will continue normal monitoring.".into(),
    )
    .await;
    Err(last_error)
}

async fn deliver_brrr_notification(
    s: &AppState,
    client: &reqwest::Client,
    config: &config::BrrrConfig,
    message: &str,
) -> Result<(u8, String), String> {
    let household = s.config.load().household.clone();
    let interruption_level =
        notification_interruption_level(message, config, &household, Utc::now().hour());
    let payload = BrrrNotification {
        title: &config.title,
        message,
        thread_id: "haven-home",
        sound: &config.sound,
        interruption_level,
        volume: (interruption_level == "critical").then_some(config.critical_volume),
        expiration_date: (Utc::now() + Duration::minutes(config.expiration_minutes)).to_rfc3339(),
    };
    let mut last_error = "notification delivery failed".to_owned();
    for attempt in 1..=config.max_attempts {
        match client
            .post("https://api.brrr.now/v1/send")
            .bearer_auth(&config.webhook_key)
            .json(&payload)
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => {
                tracing::debug!(attempt, interruption_level, "brrr notification delivered");
                return Ok((attempt, interruption_level.to_owned()));
            }
            Ok(response) => {
                let status = response.status();
                last_error = format!("brrr rejected the alert ({status})");
                if status.is_client_error() && status.as_u16() != 429 {
                    break;
                }
            }
            Err(error) => last_error = error.to_string(),
        }
        if attempt < config.max_attempts {
            let delay = config
                .retry_seconds
                .saturating_mul(2_u64.pow(u32::from(attempt - 1)));
            tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
        }
    }
    tracing::warn!(error = %last_error, "brrr notification delivery failed");
    Err(last_error)
}

fn notification_interruption_level<'a>(
    message: &str,
    config: &'a config::BrrrConfig,
    household: &config::HouseholdConfig,
    hour: u32,
) -> &'a str {
    let normalized = message.to_ascii_lowercase();
    if config
        .critical_keywords
        .iter()
        .any(|keyword| normalized.contains(&keyword.to_ascii_lowercase()))
    {
        return "critical";
    }
    if config
        .time_sensitive_keywords
        .iter()
        .any(|keyword| normalized.contains(&keyword.to_ascii_lowercase()))
    {
        return "time-sensitive";
    }
    let quiet = if household.quiet_hours_start <= household.quiet_hours_end {
        (household.quiet_hours_start..household.quiet_hours_end).contains(&hour)
    } else {
        hour >= household.quiet_hours_start || hour < household.quiet_hours_end
    };
    if quiet {
        &config.quiet_hours_interruption_level
    } else {
        &config.interruption_level
    }
}
async fn record_activity(s: &AppState, kind: &str, title: String, reason: String, outcome: String) {
    let mut activity = s.activity.write().await;
    if activity.len() >= 200 {
        activity.pop_back();
    }
    let entry = ActivityEntry {
        id: Uuid::new_v4(),
        kind: kind.into(),
        title,
        reason,
        outcome,
        created_at: Utc::now(),
    };
    activity.push_front(entry.clone());
    drop(activity);
    let _ = s.tx.send(RealtimeEvent::ActivityCreated { entry });
}
async fn context_engine(s: AppState) {
    let mut empty_since = None;
    let mut person_last_seen = HashMap::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(5));
    loop {
        tick.tick().await;
        let household = s.config.load().household.clone();
        let grace_seconds = household.away_grace_seconds;
        let occupied_rooms = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .filter(|room| {
                    room.devices
                        .iter()
                        .flat_map(|device| &device.capabilities)
                        .any(|capability| {
                            matches!(capability.kind, CapabilityKind::Occupancy)
                                && capability.value == CapabilityValue::Boolean(true)
                        })
                })
                .map(|room| room.name.clone())
                .collect::<Vec<_>>()
        };
        let now = Utc::now();
        let network = s.network.read().await.clone();
        let people = evaluate_network_presence(&household, &network, &mut person_last_seen, now);
        let people_home = people
            .iter()
            .filter(|person| person.state == PersonPresenceState::Home)
            .map(|person| person.name.as_str())
            .collect::<Vec<_>>();
        let network_unknown = people
            .iter()
            .any(|person| person.state == PersonPresenceState::Unknown);
        let presence_active = !occupied_rooms.is_empty() || !people_home.is_empty();
        let current = s.context.read().await.clone();
        if current.manual_until.is_some_and(|until| until > now) {
            empty_since = None;
            update_context_observation(
                &s,
                occupied_rooms,
                people,
                current.evidence,
                format!(
                    "Automatic mode selection resumes at {}.",
                    current
                        .manual_until
                        .map(|until| until.format("%H:%M UTC").to_string())
                        .unwrap_or_default()
                ),
            )
            .await;
            continue;
        }
        if network_unknown && !presence_active {
            empty_since = None;
            update_context_observation(
                &s,
                occupied_rooms,
                people,
                "Room sensors are quiet while trusted network presence reconnects.".into(),
                "Away mode is paused until presence confidence returns.".into(),
            )
            .await;
        } else if !presence_active {
            let since = *empty_since.get_or_insert(now);
            let elapsed = (now - since).num_seconds();
            if elapsed >= grace_seconds {
                let quiet_period = quiet_period_label(grace_seconds);
                transition_mode(
                    &s,
                    HouseholdMode::Away,
                    format!("No room or trusted person has reported presence for {quiet_period}."),
                    None,
                    occupied_rooms,
                    people,
                )
                .await;
            } else {
                update_context_observation(
                    &s,
                    occupied_rooms,
                    people,
                    "No trusted presence is currently detected.".into(),
                    format!(
                        "Away mode in {} minutes if the home stays quiet.",
                        ((grace_seconds - elapsed + 59) / 60).max(1)
                    ),
                )
                .await;
            }
        } else {
            empty_since = None;
            let night =
                now.hour() >= household.quiet_hours_start || now.hour() < household.quiet_hours_end;
            let evidence = household_presence_evidence(&occupied_rooms, &people_home);
            transition_mode(
                &s,
                if night {
                    HouseholdMode::Night
                } else {
                    HouseholdMode::Home
                },
                evidence,
                None,
                occupied_rooms,
                people,
            )
            .await;
        }
    }
}

fn evaluate_network_presence(
    household: &config::HouseholdConfig,
    network: &NetworkOverview,
    last_seen: &mut HashMap<String, chrono::DateTime<Utc>>,
    now: chrono::DateTime<Utc>,
) -> Vec<PersonPresence> {
    let network_connected = network.status == "connected";
    household
        .members
        .iter()
        .map(|member| {
            let client = network.clients.iter().find(|client| {
                member
                    .network_client_ids
                    .iter()
                    .any(|id| id.eq_ignore_ascii_case(&client.id))
            });
            if network_connected && let Some(client) = client {
                last_seen.insert(member.id.clone(), now);
                return PersonPresence {
                    id: member.id.clone(),
                    name: member.name.clone(),
                    state: PersonPresenceState::Home,
                    source: Some(match &client.connected_to {
                        Some(access_point) => format!("{} · {access_point}", client.name),
                        None => client.name.clone(),
                    }),
                };
            }
            if last_seen.get(&member.id).is_some_and(|seen| {
                (now - *seen).num_seconds() <= household.network_presence_grace_seconds
            }) {
                return PersonPresence {
                    id: member.id.clone(),
                    name: member.name.clone(),
                    state: PersonPresenceState::Home,
                    source: Some("Recently seen on the home network".into()),
                };
            }
            PersonPresence {
                id: member.id.clone(),
                name: member.name.clone(),
                state: if network_connected {
                    PersonPresenceState::Away
                } else {
                    PersonPresenceState::Unknown
                },
                source: (!network_connected).then(|| "UniFi presence is reconnecting".into()),
            }
        })
        .collect()
}

fn household_presence_evidence(occupied_rooms: &[String], people_home: &[&str]) -> String {
    match (people_home.is_empty(), occupied_rooms.is_empty()) {
        (false, false) => format!(
            "{} at home, with presence active in {}.",
            people_home.join(" and "),
            occupied_rooms.join(", ")
        ),
        (false, true) => format!(
            "{} at home through a trusted network device.",
            people_home.join(" and ")
        ),
        (true, false) => format!("Presence is active in {}.", occupied_rooms.join(", ")),
        (true, true) => "No trusted presence is currently detected.".into(),
    }
}
fn quiet_period_label(seconds: i64) -> String {
    if seconds < 60 {
        format!("{seconds} seconds")
    } else {
        let minutes = seconds / 60;
        format!(
            "{minutes} {}",
            if minutes == 1 { "minute" } else { "minutes" }
        )
    }
}
async fn schedule_engine(s: AppState) {
    let mut fired = HashSet::<(String, chrono::NaiveDate)>::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(15));
    loop {
        tick.tick().await;
        let now = Utc::now();
        let today = now.date_naive();
        let weekday = now.weekday().to_string().to_lowercase();
        let weekday = &weekday[..3];
        let schedules = s.config.load().schedules.clone();
        for schedule in schedules.into_iter().filter(|schedule| schedule.enabled) {
            let Ok(time) = NaiveTime::parse_from_str(&schedule.time, "%H:%M") else {
                continue;
            };
            if time.hour() != now.hour()
                || time.minute() != now.minute()
                || (!schedule.days.is_empty()
                    && !schedule
                        .days
                        .iter()
                        .any(|day| day.eq_ignore_ascii_case(weekday)))
            {
                continue;
            }
            let key = (schedule.id.clone(), today);
            if fired.contains(&key) {
                continue;
            }
            if let Some(pool) = &s.pool {
                match sqlx::query(
                    "INSERT INTO scheduled_runs (schedule_id,local_date) VALUES ($1,$2) ON CONFLICT DO NOTHING",
                )
                .bind(&schedule.id)
                .bind(today)
                .execute(pool)
                .await
                {
                    Ok(result) if result.rows_affected() == 0 => {
                        fired.insert(key);
                        continue;
                    }
                    Err(error) => {
                        tracing::warn!(%error, schedule = %schedule.id, "could not reserve scheduled run");
                        continue;
                    }
                    Ok(_) => {}
                }
            }
            let scene = s
                .scenes
                .read()
                .await
                .iter()
                .find(|scene| scene.name.eq_ignore_ascii_case(&schedule.scene))
                .map(|scene| scene.id);
            if let Some(scene_id) = scene {
                let reason = format!(
                    "The {} schedule reached {} UTC.",
                    schedule.name, schedule.time
                );
                if execute_scene(&s, scene_id, &reason).await.is_ok() {
                    fired.insert(key);
                }
            } else {
                tracing::warn!(
                    schedule = %schedule.id,
                    scene = %schedule.scene,
                    "scheduled scene was not found"
                );
            }
        }
        let automations = s.automations.read().await.clone();
        for automation in automations
            .into_iter()
            .filter(|automation| automation.enabled)
        {
            let AutomationTrigger::Time { time, days } = &automation.trigger else {
                continue;
            };
            let Ok(time) = NaiveTime::parse_from_str(time, "%H:%M") else {
                continue;
            };
            if time.hour() != now.hour()
                || time.minute() != now.minute()
                || (!days.is_empty() && !days.iter().any(|day| day.eq_ignore_ascii_case(weekday)))
            {
                continue;
            }
            let schedule_id = format!("automation:{}", automation.id);
            let key = (schedule_id.clone(), today);
            if fired.contains(&key) {
                continue;
            }
            if let Some(pool) = &s.pool {
                match sqlx::query(
                    "INSERT INTO scheduled_runs (schedule_id,local_date) VALUES ($1,$2) ON CONFLICT DO NOTHING",
                )
                .bind(&schedule_id)
                .bind(today)
                .execute(pool)
                .await
                {
                    Ok(result) if result.rows_affected() == 0 => {
                        fired.insert(key);
                        continue;
                    }
                    Err(error) => {
                        tracing::warn!(%error, automation = %automation.id, "could not reserve automation run");
                        continue;
                    }
                    Ok(_) => {}
                }
            }
            if conditions_match(&s, &automation.conditions).await {
                let state = s.clone();
                let reason = format!("Its scheduled time reached {time} UTC.");
                tokio::spawn(async move {
                    dispatch_automation(&state, &automation, "time", &reason).await;
                });
            }
            fired.insert(key);
        }
    }
}
async fn transition_mode(
    s: &AppState,
    mode: HouseholdMode,
    evidence: String,
    manual_until: Option<chrono::DateTime<Utc>>,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
) {
    let previous = s.context.read().await.mode.clone();
    if previous == mode && manual_until.is_none() {
        let next_action = automatic_context_next_action(&mode, &s.config.load().household);
        update_context_observation(s, occupied_rooms, people, evidence, next_action).await;
        return;
    }
    let next_action = automatic_context_next_action(&mode, &s.config.load().household);
    let context = HouseholdContext {
        mode: mode.clone(),
        occupied_rooms,
        people,
        evidence: evidence.clone(),
        next_action,
        since: Utc::now(),
        manual_until,
    };
    *s.context.write().await = context.clone();
    let label = format!("{:?}", mode);
    record_activity(
        s,
        "context",
        format!("{label} mode activated"),
        evidence,
        "Household automations are evaluating the new mode.".into(),
    )
    .await;
    let _ = s.tx.send(RealtimeEvent::ContextChanged { context });
    evaluate_household_mode_transition(s, &previous, &mode).await;
}

fn automatic_context_next_action(
    mode: &HouseholdMode,
    household: &config::HouseholdConfig,
) -> String {
    match mode {
        HouseholdMode::Home => "Haven will adapt as presence moves between rooms.".into(),
        HouseholdMode::Away => "Haven is watching for unexpected activity and your return.".into(),
        HouseholdMode::Night => format!(
            "Quiet-hour routines remain active until {:02}:00 UTC.",
            household.quiet_hours_end
        ),
        HouseholdMode::Holiday => "Holiday mode remains active until its override expires.".into(),
    }
}

async fn update_context_observation(
    s: &AppState,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
    evidence: String,
    next_action: String,
) {
    let changed = {
        let mut context = s.context.write().await;
        let changed = context.occupied_rooms != occupied_rooms
            || context.people != people
            || context.evidence != evidence
            || context.next_action != next_action;
        context.occupied_rooms = occupied_rooms;
        context.people = people;
        context.evidence = evidence;
        context.next_action = next_action;
        changed.then(|| context.clone())
    };
    if let Some(context) = changed {
        let _ = s.tx.send(RealtimeEvent::ContextChanged { context });
    }
}
async fn realtime(ws: WebSocketUpgrade, State(s): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| socket_task(socket, s.tx.subscribe()))
}
async fn socket_task(socket: WebSocket, mut rx: broadcast::Receiver<RealtimeEvent>) {
    let (mut out, mut input) = socket.split();
    loop {
        tokio::select! {Ok(event)=rx.recv()=>if let Ok(text)=serde_json::to_string(&event)&&out.send(Message::Text(text.into())).await.is_err(){break},msg=input.next()=>if msg.is_none(){break}}
    }
}
async fn apply_event(
    s: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: CapabilityValue,
    source: &str,
) -> Result<DeviceEvent, StatusCode> {
    let first = apply_event_once(s, device_id, capability_id, value, source).await?;
    let mut changed = VecDeque::from([capability_id]);
    let mut applied = 0usize;
    while let Some(source_id) = changed.pop_front() {
        if applied >= 64 {
            tracing::warn!("derived helper update limit reached");
            break;
        }
        for (derived_device, derived_capability, derived_value) in
            calculated_helper_updates(s, source_id).await
        {
            let behavior = helper_behavior(s, derived_device).await;
            apply_event_once(
                s,
                derived_device,
                derived_capability,
                derived_value.clone(),
                "helper",
            )
            .await?;
            changed.push_back(derived_capability);
            applied += 1;
            if let Some((HelperKind::Alert, _, name)) = behavior.as_ref()
                && derived_value.boolean() == Some(true)
            {
                create_notification(s, format!("{name} is active.")).await;
            }
            if let Some((kind, Some(actuator_capability_id), _)) = behavior
                && matches!(
                    kind,
                    HelperKind::GenericThermostat | HelperKind::GenericHygrostat
                )
                && let Some(active) = derived_value.boolean()
                && let Some(actuator_device_id) =
                    capability_device_id(s, actuator_capability_id).await
            {
                let _ = s.controller_tx.send(ControllerCommand {
                    device_id: actuator_device_id,
                    capability_id: actuator_capability_id,
                    value: active,
                });
            }
        }
    }
    Ok(first)
}

async fn controller_command_engine(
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

async fn calculated_helper_updates(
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
    if candidates.is_empty() {
        return vec![];
    }
    let wanted = candidates
        .iter()
        .flat_map(|(_, _, _, definition)| &definition.source_capability_ids)
        .copied()
        .collect::<HashSet<_>>();
    let mut history = HashMap::<Uuid, Vec<helpers::Observation>>::new();
    for point in state.history.read().await.iter() {
        if wanted.contains(&point.capability_id) {
            history
                .entry(point.capability_id)
                .or_default()
                .push(helpers::Observation {
                    timestamp: point.timestamp,
                    value: point.value,
                });
        }
    }
    candidates
        .into_iter()
        .filter_map(|(device_id, capability_id, previous, definition)| {
            let next = helpers::evaluate(&definition, &current, &history)?;
            (!capability_values_equal(&previous, &next)).then_some((device_id, capability_id, next))
        })
        .collect()
}

fn capability_values_equal(left: &CapabilityValue, right: &CapabilityValue) -> bool {
    match (left, right) {
        (CapabilityValue::Number(left), CapabilityValue::Number(right)) => {
            (left - right).abs() < 0.000_001
        }
        _ => left == right,
    }
}

async fn apply_event_once(
    s: &AppState,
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
    let mut home = s.home.write().await;
    let cap = home
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.devices)
        .find(|d| d.id == device_id)
        .and_then(|d| d.capabilities.iter_mut().find(|c| c.id == capability_id))
        .ok_or(StatusCode::NOT_FOUND)?;
    if !cap.accepts(&value) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let previous = cap.value.clone();
    cap.value = value.clone();
    drop(home);
    let history_value = value
        .number()
        .or_else(|| value.boolean().map(|value| if value { 1.0 } else { 0.0 }));
    if let Some(v) = history_value {
        let mut h = s.history.write().await;
        if h.len() >= 10000 {
            h.pop_front();
        }
        h.push_back(HistoryPoint {
            capability_id,
            timestamp: event.timestamp,
            value: v,
        });
    }
    persist_device_timeline(
        s,
        DeviceTimelineEvent {
            id: event.event_id,
            device_id: event.device_id,
            event_type: "device_state_changed".into(),
            capability_id: Some(event.capability_id),
            capability_name: None,
            value: Some(event.value.clone()),
            source: event.source.clone(),
            timestamp: event.timestamp,
        },
    )
    .await;
    if let Some(pool) = &s.pool
        && let Some(number) = history_value
        && let Err(error) = sqlx::query("INSERT INTO sensor_history (capability_id,recorded_at,value) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING")
            .bind(event.capability_id).bind(event.timestamp).bind(number).execute(pool).await {
        tracing::warn!(%error, "history persistence failed");
    }
    let _ = s.tx.send(RealtimeEvent::StateChanged {
        event: event.clone(),
    });
    let _ = s.automation_tx.send(StateTransition {
        capability_id,
        previous,
        current: value,
    });
    Ok(event)
}

async fn persist_device_timeline(state: &AppState, event: DeviceTimelineEvent) {
    {
        let mut events = state.device_events.write().await;
        if events.len() >= 1000 {
            events.pop_front();
        }
        events.push_back(event.clone());
    }
    if let Some(pool) = &state.pool {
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
}
async fn bluetooth_scanner(s: AppState) {
    loop {
        if !s.config.load().bluetooth.enabled {
            *s.bluetooth_status.write().await = "disabled".into();
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        *s.bluetooth_status.write().await = "starting".into();
        if let Err(error) = run_bluetooth_scan(&s).await {
            tracing::warn!(%error, "native Bluetooth scan stopped");
            *s.bluetooth_status.write().await = "unavailable".into();
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    }
}

async fn run_bluetooth_scan(s: &AppState) -> anyhow::Result<()> {
    let initial_config = s.config.load().bluetooth.clone();
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("no Bluetooth adapter found"))?;
    let mut events = adapter.events().await?;
    adapter.start_scan(ScanFilter::default()).await?;
    *s.bluetooth_status.write().await = "scanning".into();
    let bthome_uuid = Uuid::from_u128(0x0000fcd2_0000_1000_8000_00805f9b34fb);
    let mut config_tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tokio::select! {
            _ = config_tick.tick() => {
                if s.config.load().bluetooth != initial_config {
                    adapter.stop_scan().await?;
                    return Ok(());
                }
            }
            Some(event) = events.next() => {
                if let CentralEvent::ServiceDataAdvertisement { id, service_data } = event
                    && let Some(data) = service_data.get(&bthome_uuid)
                {
                    let peripheral = adapter.peripheral(&id).await?;
                    let properties = peripheral.properties().await?;
                    let address = properties
                        .as_ref()
                        .map(|value| value.address.to_string())
                        .unwrap_or_else(|| format!("{id:?}"));
                    let configured_key = s
                        .config
                        .load()
                        .bluetooth
                        .keys
                        .iter()
                        .find(|(configured, _)| configured.eq_ignore_ascii_case(&address))
                        .map(|(_, key)| key.clone());
                    let observations = if data.first().is_some_and(|info| info & 1 == 1) {
                        let Some(key) = configured_key
                            .as_deref()
                            .and_then(parse_hex_array::<16>)
                        else {
                            continue;
                        };
                        let Some(mac) = parse_bluetooth_mac(&address) else {
                            continue;
                        };
                        let Some((counter, observations)) =
                            integrations::decode_bthome_v2_encrypted(data, &mac, &key)
                        else {
                            continue;
                        };
                        let mut counters = s.bthome_counters.write().await;
                        if counters
                            .get(&address)
                            .is_some_and(|previous| counter <= *previous)
                        {
                            continue;
                        }
                        counters.insert(address.clone(), counter);
                        observations
                    } else {
                        // Once a device has a key, reject plaintext packets from its address
                        // instead of allowing an attacker to downgrade it to unencrypted data.
                        if configured_key.is_some() {
                            continue;
                        }
                        integrations::decode_bthome_v2(data)
                    };
                    if observations.is_empty() {
                        continue;
                    }
                    let name = properties
                        .as_ref()
                        .and_then(|value| value.local_name.clone())
                        .unwrap_or_else(|| "BTHome sensor".into());
                    let rssi = properties.as_ref().and_then(|value| value.rssi);
                    ingest_observations(
                        s,
                        &address,
                        &name,
                        "bthome_v2",
                        rssi,
                        observations,
                    )
                    .await;
                }
            }
            else => return Err(anyhow::anyhow!("Bluetooth event stream ended")),
        }
    }
}

async fn bluetooth_gatt_supervisor(state: AppState) {
    let mut applied: Option<config::BluetoothConfig> = None;
    let mut tasks: Vec<tokio::task::JoinHandle<()>> = Vec::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tick.tick().await;
        let next = state.config.load().bluetooth.clone();
        if applied.as_ref() == Some(&next) {
            continue;
        }
        for task in tasks.drain(..) {
            task.abort();
        }
        state.bluetooth_gatt_commands.write().await.clear();
        applied = Some(next.clone());
        if !next.enabled || !next.active_scan || next.gatt_devices.is_empty() {
            continue;
        }
        let manager = match Manager::new().await {
            Ok(manager) => manager,
            Err(error) => {
                tracing::warn!(%error, "could not create Bluetooth GATT manager");
                applied = None;
                continue;
            }
        };
        let adapters = match manager.adapters().await {
            Ok(adapters) => adapters,
            Err(error) => {
                tracing::warn!(%error, "could not list Bluetooth adapters for GATT");
                applied = None;
                continue;
            }
        };
        let adapter = if next.adapter == "auto" {
            adapters.into_iter().next()
        } else {
            let mut selected = None;
            for adapter in adapters {
                if adapter
                    .adapter_info()
                    .await
                    .is_ok_and(|name| name.contains(&next.adapter))
                {
                    selected = Some(adapter);
                    break;
                }
            }
            selected
        };
        let Some(adapter) = adapter else {
            tracing::warn!(adapter = %next.adapter, "configured Bluetooth adapter was not found");
            applied = None;
            continue;
        };
        if let Err(error) = adapter.start_scan(ScanFilter::default()).await {
            tracing::warn!(%error, "could not start active Bluetooth GATT scan");
            applied = None;
            continue;
        }
        for device in next.gatt_devices {
            let task_state = state.clone();
            let task_adapter = adapter.clone();
            tasks.push(tokio::spawn(async move {
                bluetooth_gatt_device_loop(task_state, task_adapter, device).await;
            }));
        }
    }
}

async fn bluetooth_gatt_device_loop(
    state: AppState,
    adapter: btleplug::platform::Adapter,
    config: config::BluetoothGattDeviceConfig,
) {
    loop {
        if let Err(error) = bluetooth_gatt_session(&state, &adapter, &config).await {
            tracing::warn!(device = %config.name, %error, "Bluetooth GATT session disconnected");
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn bluetooth_gatt_session(
    state: &AppState,
    adapter: &btleplug::platform::Adapter,
    device_config: &config::BluetoothGattDeviceConfig,
) -> anyhow::Result<()> {
    let peripheral = loop {
        let mut found = None;
        for candidate in adapter.peripherals().await? {
            if candidate.properties().await?.is_some_and(|properties| {
                properties
                    .address
                    .to_string()
                    .eq_ignore_ascii_case(&device_config.address)
            }) {
                found = Some(candidate);
                break;
            }
        }
        if let Some(peripheral) = found {
            break peripheral;
        }
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    };
    if !peripheral.is_connected().await? {
        tokio::time::timeout(std::time::Duration::from_secs(20), peripheral.connect())
            .await
            .map_err(|_| anyhow::anyhow!("connection timed out"))??;
    }
    peripheral.discover_services().await?;
    let characteristics = peripheral.characteristics();
    let address = format!(
        "bluetooth-gatt:{}",
        device_config.address.to_ascii_uppercase()
    );
    let mut codecs = HashMap::new();
    for characteristic in &characteristics {
        let Some(codec) = bluetooth_gatt_codec(characteristic.uuid, device_config) else {
            continue;
        };
        codecs.insert(characteristic.uuid, codec.clone());
        if codec.writable
            && characteristic
                .properties
                .intersects(CharPropFlags::WRITE | CharPropFlags::WRITE_WITHOUT_RESPONSE)
        {
            state.bluetooth_gatt_commands.write().await.insert(
                bluetooth_gatt_command_key(&address, &codec.kind),
                BluetoothGattCommandTarget {
                    peripheral: peripheral.clone(),
                    characteristic: characteristic.clone(),
                    codec: codec.clone(),
                },
            );
        }
    }
    read_bluetooth_gatt_characteristics(
        state,
        &peripheral,
        &characteristics,
        &codecs,
        &address,
        device_config,
    )
    .await;
    let mut notifications = peripheral.notifications().await?;
    for characteristic in &characteristics {
        if codecs.contains_key(&characteristic.uuid)
            && characteristic
                .properties
                .intersects(CharPropFlags::NOTIFY | CharPropFlags::INDICATE)
            && let Err(error) = peripheral.subscribe(characteristic).await
        {
            tracing::debug!(%error, uuid = %characteristic.uuid, "GATT notification is unavailable; polling remains active");
        }
    }
    let mut poll =
        tokio::time::interval(std::time::Duration::from_secs(device_config.poll_seconds));
    poll.tick().await;
    loop {
        tokio::select! {
            _ = poll.tick() => {
                if !peripheral.is_connected().await? {
                    anyhow::bail!("device disconnected");
                }
                read_bluetooth_gatt_characteristics(state, &peripheral, &characteristics, &codecs, &address, device_config).await;
            }
            Some(notification) = notifications.next() => {
                let Some(codec) = codecs.get(&notification.uuid) else { continue };
                if let Some(observation) = decode_bluetooth_gatt_value(&notification.value, codec) {
                    ingest_observations(state, &address, &device_config.name, "bluetooth_gatt", None, vec![observation]).await;
                }
            }
            else => anyhow::bail!("notification stream ended"),
        }
    }
}

async fn read_bluetooth_gatt_characteristics(
    state: &AppState,
    peripheral: &btleplug::platform::Peripheral,
    characteristics: &BTreeSet<Characteristic>,
    codecs: &HashMap<Uuid, config::BluetoothGattCharacteristicConfig>,
    address: &str,
    device_config: &config::BluetoothGattDeviceConfig,
) {
    let mut observations = Vec::new();
    for characteristic in characteristics {
        let Some(codec) = codecs.get(&characteristic.uuid) else {
            continue;
        };
        if !characteristic.properties.contains(CharPropFlags::READ) {
            continue;
        }
        match peripheral.read(characteristic).await {
            Ok(bytes) => {
                if let Some(observation) = decode_bluetooth_gatt_value(&bytes, codec) {
                    observations.push(observation);
                }
            }
            Err(error) => {
                tracing::debug!(%error, uuid = %characteristic.uuid, "GATT characteristic read failed")
            }
        }
    }
    if !observations.is_empty() {
        ingest_observations(
            state,
            address,
            &device_config.name,
            "bluetooth_gatt",
            None,
            observations,
        )
        .await;
    }
}

fn bluetooth_gatt_codec(
    uuid: Uuid,
    device: &config::BluetoothGattDeviceConfig,
) -> Option<config::BluetoothGattCharacteristicConfig> {
    if let Some(codec) = device
        .characteristics
        .iter()
        .find(|codec| Uuid::parse_str(&codec.uuid).ok() == Some(uuid))
    {
        return Some(codec.clone());
    }
    let short =
        |value: u16| Uuid::from_u128((u128::from(value) << 96) | 0x0000_1000_8000_0080_5f9b_34fb);
    let (kind, format, scale, unit) = if uuid == short(0x2A6E) {
        (
            CapabilityKind::Temperature,
            config::BluetoothGattValueFormat::Int16Le,
            0.01,
            "°C",
        )
    } else if uuid == short(0x2A6F) {
        (
            CapabilityKind::Humidity,
            config::BluetoothGattValueFormat::Uint16Le,
            0.01,
            "%",
        )
    } else if uuid == short(0x2A6D) {
        (
            CapabilityKind::Pressure,
            config::BluetoothGattValueFormat::Uint32Le,
            0.001,
            "hPa",
        )
    } else if uuid == short(0x2A19) {
        (
            CapabilityKind::Battery,
            config::BluetoothGattValueFormat::Uint8,
            1.0,
            "%",
        )
    } else {
        return None;
    };
    Some(config::BluetoothGattCharacteristicConfig {
        uuid: uuid.to_string(),
        kind,
        format,
        scale,
        offset: 0.0,
        unit: unit.into(),
        writable: false,
    })
}

fn decode_bluetooth_gatt_value(
    bytes: &[u8],
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<integrations::ObservedCapability> {
    use config::BluetoothGattValueFormat as Format;
    let value = match codec.format {
        Format::Boolean => CapabilityValue::Boolean(*bytes.first()? != 0),
        Format::Utf8 => CapabilityValue::Text(String::from_utf8(bytes.to_vec()).ok()?),
        Format::Uint8 => {
            CapabilityValue::Number(f64::from(*bytes.first()?) * codec.scale + codec.offset)
        }
        Format::Uint16Le => CapabilityValue::Number(
            f64::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Int16Le => CapabilityValue::Number(
            f64::from(i16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Uint32Le => CapabilityValue::Number(
            u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Int32Le => CapabilityValue::Number(
            i32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Float32Le => CapabilityValue::Number(
            f64::from(f32::from_le_bytes(bytes.get(..4)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
    };
    Some(integrations::ObservedCapability {
        name: None,
        kind: codec.kind.clone(),
        value,
        unit: (!codec.unit.is_empty()).then(|| codec.unit.clone()),
        writable: codec.writable,
        options: Vec::new(),
    })
}

fn encode_bluetooth_gatt_value(
    value: &CapabilityValue,
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<Vec<u8>> {
    use config::BluetoothGattValueFormat as Format;
    match (&codec.format, value) {
        (Format::Boolean, CapabilityValue::Boolean(value)) => Some(vec![u8::from(*value)]),
        (Format::Utf8, CapabilityValue::Text(value)) => Some(value.as_bytes().to_vec()),
        (format, CapabilityValue::Number(value)) => {
            if codec.scale == 0.0 {
                return None;
            }
            let raw = (value - codec.offset) / codec.scale;
            match format {
                Format::Uint8 => Some(vec![raw.round() as u8]),
                Format::Uint16Le => Some((raw.round() as u16).to_le_bytes().to_vec()),
                Format::Int16Le => Some((raw.round() as i16).to_le_bytes().to_vec()),
                Format::Uint32Le => Some((raw.round() as u32).to_le_bytes().to_vec()),
                Format::Int32Le => Some((raw.round() as i32).to_le_bytes().to_vec()),
                Format::Float32Le => Some((raw as f32).to_le_bytes().to_vec()),
                Format::Boolean | Format::Utf8 => None,
            }
        }
        _ => None,
    }
}

fn bluetooth_gatt_command_key(address: &str, kind: &CapabilityKind) -> String {
    let kind = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".into());
    format!("{address}:{kind}")
}

fn parse_hex_array<const N: usize>(value: &str) -> Option<[u8; N]> {
    hex::decode(value).ok()?.try_into().ok()
}

fn parse_bluetooth_mac(address: &str) -> Option<[u8; 6]> {
    let compact = address.replace([':', '-'], "");
    let mut mac = parse_hex_array::<6>(&compact)?;
    mac.reverse();
    Some(mac)
}

async fn record_discovery(s: &AppState, discovery: integrations::DiscoveredDevice) {
    if s.home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.metadata.address.as_deref() == Some(&discovery.address))
    {
        return;
    }
    let mut items = s.discoveries.write().await;
    if let Some(existing) = items
        .iter_mut()
        .find(|item| item.address == discovery.address)
    {
        existing.name = discovery.name;
        existing.protocol = discovery.protocol;
        existing.manufacturer = discovery.manufacturer;
        existing.model = discovery.model;
        existing.last_seen = discovery.last_seen;
        existing.rssi = discovery.rssi;
        for observation in discovery.observations {
            if let Some(current) = existing
                .observations
                .iter_mut()
                .find(|current| current.kind == observation.kind)
            {
                *current = observation;
            } else {
                existing.observations.push(observation);
            }
        }
        drop(items);
        send_discovery_changed(s);
        return;
    }
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(discovery);
    drop(items);
    send_discovery_changed(s);
}

fn send_discovery_changed(state: &AppState) {
    let _ = state.tx.send(RealtimeEvent::NativeDiscoveryChanged);
}

async fn mqtt_adapter(s: AppState) {
    loop {
        let config = s.config.load().mqtt.clone();
        if !config.enabled {
            *s.mqtt_status.write().await = "disabled".into();
            *s.mqtt_client.write().await = None;
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        *s.mqtt_status.write().await = "connecting".into();
        if let Err(error) = run_mqtt_adapter(&s, &config).await {
            tracing::warn!(%error, "MQTT adapter stopped");
            *s.mqtt_status.write().await = "unavailable".into();
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        *s.mqtt_client.write().await = None;
    }
}

async fn run_mqtt_adapter(s: &AppState, config: &config::MqttConfig) -> anyhow::Result<()> {
    let authority = config
        .broker
        .strip_prefix("mqtt://")
        .unwrap_or(&config.broker);
    let (host, port) = authority
        .rsplit_once(':')
        .map(|(host, port)| (host, port.parse::<u16>().unwrap_or(1883)))
        .unwrap_or((authority, 1883));
    let mut options = MqttOptions::new(format!("haven-{}", Uuid::new_v4()), host, port);
    options.set_keep_alive(std::time::Duration::from_secs(20));
    if !config.username.is_empty() {
        options.set_credentials(&config.username, &config.password);
    }
    let (client, mut eventloop) = AsyncClient::new(options, 64);
    client
        .subscribe(format!("{}/#", config.zigbee2mqtt_topic), QoS::AtLeastOnce)
        .await?;
    client
        .subscribe(format!("{}/#", config.discovery_topic), QoS::AtLeastOnce)
        .await?;
    *s.mqtt_client.write().await = Some(MqttPublisher {
        client: client.clone(),
        topic_prefix: config.zigbee2mqtt_topic.clone(),
    });
    *s.mqtt_status.write().await = "connected".into();
    loop {
        if s.config.load().mqtt != *config {
            return Ok(());
        }
        let event = tokio::time::timeout(std::time::Duration::from_secs(2), eventloop.poll()).await;
        let Ok(event) = event else {
            continue;
        };
        if let Event::Incoming(Incoming::Publish(message)) = event? {
            if message
                .topic
                .starts_with(&format!("{}/", config.discovery_topic))
            {
                let entities = integrations::mqtt_discovery_entities(
                    &config.discovery_topic,
                    &message.topic,
                    &message.payload,
                );
                for entity in entities {
                    if let Some(state_topic) = &entity.state_topic {
                        client.subscribe(state_topic, QoS::AtLeastOnce).await?;
                    }
                    if let Some(metadata_topic) = &entity.metadata_topic {
                        client.subscribe(metadata_topic, QoS::AtLeastOnce).await?;
                    }
                    if let Some(availability_topic) = &entity.availability_topic {
                        client
                            .subscribe(availability_topic, QoS::AtLeastOnce)
                            .await?;
                    }
                    let default_value = mqtt_default_observation(&entity);
                    record_discovery(
                        s,
                        integrations::DiscoveredDevice {
                            address: entity.address.clone(),
                            name: entity.name.clone(),
                            protocol: "mqtt".into(),
                            manufacturer: None,
                            model: None,
                            last_seen: Utc::now(),
                            rssi: None,
                            observations: vec![default_value],
                        },
                    )
                    .await;
                    s.mqtt_discovery
                        .write()
                        .await
                        .insert(format!("{}:{:?}", entity.address, entity.kind), entity);
                }
                continue;
            }
            let availability_entities = s
                .mqtt_discovery
                .read()
                .await
                .values()
                .filter(|entity| {
                    entity.availability_topic.as_deref() == Some(message.topic.as_str())
                })
                .cloned()
                .collect::<Vec<_>>();
            if !availability_entities.is_empty() {
                let mut addresses = std::collections::HashSet::new();
                for entity in availability_entities {
                    if addresses.insert(entity.address.clone())
                        && let Some(available) = entity.availability(&message.payload)
                    {
                        set_external_availability(s, &entity.address, available).await;
                    }
                }
                continue;
            }
            let segment_observations = {
                let mut registry = s.mqtt_discovery.write().await;
                registry
                    .values_mut()
                    .filter(|entity| {
                        entity.metadata_topic.as_deref() == Some(message.topic.as_str())
                    })
                    .filter_map(|entity| {
                        entity
                            .segment_observation(&message.payload)
                            .map(|observation| {
                                (entity.address.clone(), entity.name.clone(), observation)
                            })
                    })
                    .collect::<Vec<_>>()
            };
            for (address, name, observation) in segment_observations {
                ingest_observations(s, &address, &name, "mqtt", None, vec![observation]).await;
            }
            let prefix = format!("{}/", config.zigbee2mqtt_topic);
            if let Some(device_name) = message.topic.strip_prefix(&prefix)
                && !device_name.is_empty()
                && !device_name.contains('/')
                && device_name != "bridge"
                && let Ok(payload) = serde_json::from_slice::<serde_json::Value>(&message.payload)
            {
                let observations = integrations::zigbee2mqtt_observations(&payload);
                if !observations.is_empty() {
                    ingest_observations(
                        s,
                        &format!("zigbee2mqtt:{device_name}"),
                        device_name,
                        "zigbee2mqtt",
                        None,
                        observations,
                    )
                    .await;
                }
                continue;
            }
            let entities = s
                .mqtt_discovery
                .read()
                .await
                .values()
                .filter(|entity| entity.state_topic.as_deref() == Some(message.topic.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            for entity in entities {
                if let Some(observation) = entity.observation(&message.payload) {
                    ingest_observations(
                        s,
                        &entity.address,
                        &entity.name,
                        "mqtt",
                        None,
                        vec![observation],
                    )
                    .await;
                }
            }
        }
    }
}

async fn set_external_availability(s: &AppState, address: &str, available: bool) {
    let changed = {
        let mut home = s.home.write().await;
        home.rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .and_then(|device| {
                if device.available == available {
                    return None;
                }
                device.available = available;
                if available {
                    device.metadata.last_seen = Some(Utc::now());
                }
                Some((device.id, device.name.clone()))
            })
    };
    let Some((device_id, name)) = changed else {
        return;
    };
    let timestamp = Utc::now();
    let _ = s.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
        device_id,
        available,
        timestamp,
    });
    record_availability_event(s, device_id, available, "integration", timestamp).await;
    record_activity(
        s,
        "system",
        format!(
            "{name} is {}",
            if available { "online" } else { "unavailable" }
        ),
        if available {
            "Its integration reported that it is online."
        } else {
            "Its integration reported that it is offline."
        }
        .into(),
        if available {
            "Automations and controls can use it again."
        } else {
            "Haven will wait for the device to report online before sending controls."
        }
        .into(),
    )
    .await;
}

fn mqtt_default_observation(
    entity: &integrations::MqttDiscoveryEntity,
) -> integrations::ObservedCapability {
    if entity.kind == CapabilityKind::VacuumAreas {
        return integrations::ObservedCapability {
            name: None,
            kind: CapabilityKind::VacuumAreas,
            value: CapabilityValue::TextList(vec!["whole_home".into()]),
            unit: None,
            writable: entity.writable(),
            options: entity.options.clone(),
        };
    }
    entity
        .observation(b"0")
        .or_else(|| entity.observation(b"OFF"))
        .or_else(|| entity.observation(b"unknown"))
        .unwrap_or(integrations::ObservedCapability {
            name: None,
            kind: entity.kind.clone(),
            value: entity
                .options
                .first()
                .cloned()
                .map(CapabilityValue::Text)
                .unwrap_or_else(|| CapabilityValue::Text("unknown".into())),
            unit: entity.unit.clone(),
            writable: entity.writable(),
            options: entity.options.clone(),
        })
}

async fn zigbee_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zigbee::ObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        let name = batch
            .address
            .strip_prefix("zigbee:")
            .and_then(|address| address.rsplit(':').next())
            .map_or_else(
                || "Zigbee device".to_owned(),
                |suffix| format!("Zigbee device {suffix}"),
            );
        ingest_observations(
            &state,
            &batch.address,
            &name,
            "zigbee",
            batch.rssi,
            batch.observations,
        )
        .await;
    }
}

async fn matter_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<matter::MatterObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "matter",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

async fn homekit_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<homekit::HomeKitObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "homekit",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

async fn zwave_observation_engine(
    state: AppState,
    mut receiver: mpsc::UnboundedReceiver<zwave::ZWaveObservationBatch>,
) {
    while let Some(batch) = receiver.recv().await {
        ingest_observations_with_metadata(
            &state,
            &batch.address,
            &batch.name,
            "zwave",
            None,
            batch.manufacturer,
            batch.model,
            batch.observations,
        )
        .await;
    }
}

async fn ingest_observations(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    observations: Vec<integrations::ObservedCapability>,
) {
    ingest_observations_with_metadata(s, address, name, protocol, rssi, None, None, observations)
        .await;
}

#[allow(clippy::too_many_arguments)]
async fn ingest_observations_with_metadata(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    rssi: Option<i16>,
    manufacturer: Option<String>,
    model: Option<String>,
    observations: Vec<integrations::ObservedCapability>,
) {
    let target = {
        let mut home = s.home.write().await;
        home.rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .map(|device| {
                let recovered = !device.available;
                device.available = true;
                device.metadata.last_seen = Some(Utc::now());
                let (added_capabilities, targets) =
                    reconcile_device_observations(device, &observations);
                (device.id, recovered, added_capabilities, targets)
            })
    };
    if let Some((device_id, recovered, added_capabilities, targets)) = target {
        if recovered {
            let timestamp = Utc::now();
            let _ = s.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id,
                available: true,
                timestamp,
            });
            record_availability_event(s, device_id, true, protocol, timestamp).await;
        }
        for (device, capability, value) in targets {
            let _ = apply_event(s, device, capability, value, protocol).await;
        }
        if added_capabilities {
            let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
        }
    } else {
        record_discovery(
            s,
            integrations::DiscoveredDevice {
                address: address.into(),
                name: name.replace('_', " "),
                protocol: protocol.into(),
                manufacturer,
                model,
                last_seen: Utc::now(),
                rssi,
                observations,
            },
        )
        .await;
    }
}

fn reconcile_device_observations(
    device: &mut Device,
    observations: &[integrations::ObservedCapability],
) -> (bool, Vec<(Uuid, Uuid, CapabilityValue)>) {
    let mut added_capabilities = false;
    let targets = observations
        .iter()
        .filter_map(|observation| {
            let position = device.capabilities.iter().position(|capability| {
                capability.kind == observation.kind
                    && observation
                        .name
                        .as_ref()
                        .is_none_or(|name| capability.name == *name)
            });
            let position = position.unwrap_or_else(|| {
                added_capabilities = true;
                device.capabilities.push(Capability {
                    id: Uuid::new_v4(),
                    name: observation
                        .name
                        .clone()
                        .unwrap_or_else(|| capability_display_name(&observation.kind)),
                    kind: observation.kind.clone(),
                    writable: observation.writable,
                    unit: observation.unit.clone(),
                    value: observation.value.clone(),
                    state_class: observation
                        .value
                        .number()
                        .map(|_| CapabilityStateClass::Measurement),
                    options: observation.options.clone(),
                    constraints: None,
                });
                device.capabilities.len() - 1
            });
            let capability = &mut device.capabilities[position];
            capability.writable = observation.writable;
            if !observation.options.is_empty() {
                capability.options = observation.options.clone();
            }
            integrations::convert_observation_unit(
                &observation.value,
                observation.unit.as_deref(),
                capability.unit.as_deref(),
            )
            .map(|value| (device.id, capability.id, value))
        })
        .collect();
    (added_capabilities, targets)
}

async fn open_meteo_adapter(state: AppState) {
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Haven local-first home automation")
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create Open-Meteo client");
            *state.weather_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load();
        let weather = config.weather.clone();
        let coordinates = (config.household.latitude, config.household.longitude);
        drop(config);
        let current = (weather.clone(), coordinates);
        let changed = previous.as_ref() != Some(&current);
        previous = Some(current);

        if !weather.enabled {
            *state.weather_status.write().await = "disabled".into();
            if changed && state.weather_forecast.write().await.take().is_some() {
                let _ = state.tx.send(RealtimeEvent::WeatherChanged);
            }
        } else if let (Some(latitude), Some(longitude)) = coordinates {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(weather.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                match integrations::open_meteo::fetch(&client, latitude, longitude).await {
                    Ok(forecast) => {
                        *state.weather_forecast.write().await = Some(forecast);
                        *state.weather_status.write().await = "connected".into();
                        let _ = state.tx.send(RealtimeEvent::WeatherChanged);
                    }
                    Err(error) => {
                        *state.weather_status.write().await = "error".into();
                        tracing::warn!(%error, "Open-Meteo forecast update failed; retaining the last forecast");
                    }
                }
            }
        } else {
            *state.weather_status.write().await = "unconfigured".into();
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn ping_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().ping.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            let addresses = config
                .targets
                .iter()
                .map(|target| format!("ping:{}", target.address.to_ascii_lowercase()))
                .collect::<HashSet<_>>();
            state
                .discoveries
                .write()
                .await
                .retain(|device| device.protocol != "ping" || addresses.contains(&device.address));
        }
        if !config.enabled {
            *state.ping_status.write().await = "disabled".into();
        } else if config.targets.is_empty() {
            *state.ping_status.write().await = "unconfigured".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let mut failed = false;
                for target in &config.targets {
                    match integrations::ping::probe(
                        target,
                        std::time::Duration::from_secs(config.timeout_seconds),
                    )
                    .await
                    {
                        Ok(result) => {
                            ingest_observations(
                                &state,
                                &format!("ping:{}", target.address.to_ascii_lowercase()),
                                &target.name,
                                "ping",
                                None,
                                integrations::ping::observations(&result),
                            )
                            .await;
                        }
                        Err(error) => {
                            failed = true;
                            tracing::warn!(target = %target.address, %error, "ping probe failed");
                        }
                    }
                }
                *state.ping_status.write().await =
                    if failed { "error" } else { "connected" }.into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn wake_on_lan_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().wake_on_lan.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            let addresses = config
                .targets
                .iter()
                .map(|target| integrations::wake_on_lan::device_address(&target.mac))
                .collect::<HashSet<_>>();
            state.discoveries.write().await.retain(|device| {
                device.protocol != "wake_on_lan" || addresses.contains(&device.address)
            });
        }
        if !config.enabled {
            *state.wake_on_lan_status.write().await = "disabled".into();
        } else if config.targets.is_empty() {
            *state.wake_on_lan_status.write().await = "unconfigured".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let mut failed = false;
                for target in &config.targets {
                    let mut observations = vec![integrations::ObservedCapability {
                        name: None,
                        kind: CapabilityKind::Wake,
                        value: CapabilityValue::Text("ready".into()),
                        unit: None,
                        writable: true,
                        options: vec![],
                    }];
                    if !target.host.is_empty() {
                        let ping_target = config::PingTargetConfig {
                            address: target.host.clone(),
                            name: target.name.clone(),
                        };
                        match integrations::ping::probe(
                            &ping_target,
                            std::time::Duration::from_secs(config.timeout_seconds),
                        )
                        .await
                        {
                            Ok(result) => {
                                observations.extend(integrations::ping::observations(&result))
                            }
                            Err(error) => {
                                failed = true;
                                tracing::warn!(target = %target.name, %error, "Wake-on-LAN host probe failed");
                            }
                        }
                    }
                    ingest_observations_with_metadata(
                        &state,
                        &integrations::wake_on_lan::device_address(&target.mac),
                        &target.name,
                        "wake_on_lan",
                        None,
                        None,
                        None,
                        observations,
                    )
                    .await;
                }
                *state.wake_on_lan_status.write().await =
                    if failed { "error" } else { "connected" }.into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn system_monitor_adapter(state: AppState) {
    let mut monitor = integrations::system_monitor::SystemMonitor::new();
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().system_monitor.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            *state.system_monitor_status.write().await = "disabled".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed()
                        >= integrations::system_monitor::polling_delay(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let observations = monitor
                    .sample(std::path::Path::new(&config.disk_path))
                    .await;
                ingest_observations_with_metadata(
                    &state,
                    "system-monitor:local",
                    &config.name,
                    "system_monitor",
                    None,
                    Some("Haven".into()),
                    Some(std::env::consts::OS.into()),
                    observations,
                )
                .await;
                *state.system_monitor_status.write().await = "connected".into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn local_sensors_adapter(state: AppState) {
    const PROTOCOLS: [&str; 6] = [
        "uptime",
        "local_ip",
        "cpuspeed",
        "season",
        "version",
        "worldclock",
    ];
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().local_sensors.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed || !config.enabled {
            state
                .discoveries
                .write()
                .await
                .retain(|device| !PROTOCOLS.contains(&device.protocol.as_str()));
        }
        if !config.enabled {
            *state.local_sensors_status.write().await = "disabled".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed()
                        >= integrations::local_sensors::polling_delay(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let latitude = state.config.load().household.latitude;
                let (devices, failures) =
                    integrations::local_sensors::sample(&config, latitude, state.started_at).await;
                for device in devices {
                    ingest_observations_with_metadata(
                        &state,
                        &device.address,
                        &device.name,
                        &device.protocol,
                        None,
                        Some(device.manufacturer),
                        Some(device.model),
                        device.observations,
                    )
                    .await;
                }
                *state.local_sensors_status.write().await = if failures == 0 {
                    "connected"
                } else {
                    "degraded"
                }
                .into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn service_monitor_adapter(state: AppState) {
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .cookie_store(true)
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create service monitor HTTP client");
            *state.service_monitor_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().services.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed || !config.enabled {
            let mut addresses = config
                .targets
                .iter()
                .map(|target| {
                    format!(
                        "service:{}:{}",
                        integrations::service_monitor::domain(target.kind),
                        target.id
                    )
                })
                .collect::<HashSet<_>>();
            addresses.extend(
                config
                    .recipe_targets
                    .iter()
                    .map(|target| format!("service:{}:{}", target.domain.trim(), target.id)),
            );
            state.discoveries.write().await.retain(|device| {
                !device.address.starts_with("service:") || addresses.contains(&device.address)
            });
        }
        if !config.enabled || (config.targets.is_empty() && config.recipe_targets.is_empty()) {
            *state.service_monitor_status.write().await = "disabled".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let polls = config.targets.iter().map(|target| {
                    let client = client.clone();
                    async move {
                        (
                            target,
                            integrations::service_monitor::poll(&client, target).await,
                        )
                    }
                });
                let mut failures = 0_usize;
                for (target, result) in futures::future::join_all(polls).await {
                    match result {
                        Ok(sample) => {
                            ingest_observations_with_metadata(
                                &state,
                                &format!("service:{}:{}", sample.protocol, target.id),
                                &target.name,
                                sample.protocol,
                                None,
                                Some(sample.manufacturer.into()),
                                Some(sample.model.into()),
                                sample.observations,
                            )
                            .await;
                        }
                        Err(error) => {
                            failures += 1;
                            tracing::warn!(
                                service_id = %target.id,
                                domain = integrations::service_monitor::domain(target.kind),
                                %error,
                                "service poll failed"
                            );
                        }
                    }
                }
                let pollable_recipe_targets = config.recipe_targets.iter().filter(|target| {
                    crate::integration_recipes::find(target.domain.trim()).is_some_and(|recipe| {
                        recipe.delivery == crate::integration_recipes::DeliveryKind::Poll
                    })
                });
                let recipe_polls = pollable_recipe_targets.map(|target| {
                    let client = client.clone();
                    async move {
                        (
                            target,
                            integrations::recipe_monitor::poll(&client, target).await,
                        )
                    }
                });
                for (target, result) in futures::future::join_all(recipe_polls).await {
                    match result {
                        Ok(sample) => {
                            ingest_observations_with_metadata(
                                &state,
                                &format!("service:{}:{}", sample.protocol, target.id),
                                &target.name,
                                &sample.protocol,
                                None,
                                Some(sample.manufacturer),
                                Some(sample.model),
                                sample.observations,
                            )
                            .await;
                        }
                        Err(error) => {
                            failures += 1;
                            tracing::warn!(
                                service_id = %target.id,
                                domain = %target.domain,
                                %error,
                                "recipe service poll failed"
                            );
                        }
                    }
                }
                let total_targets = config.targets.len()
                    + config
                        .recipe_targets
                        .iter()
                        .filter(|target| {
                            crate::integration_recipes::find(target.domain.trim()).is_some_and(
                                |recipe| {
                                    recipe.delivery
                                        == crate::integration_recipes::DeliveryKind::Poll
                                },
                            )
                        })
                        .count();
                *state.service_monitor_status.write().await = if failures == 0 {
                    "connected"
                } else if failures == total_targets {
                    "error"
                } else {
                    "degraded"
                }
                .into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn generic_camera_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().generic_camera.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            let addresses = config
                .cameras
                .iter()
                .map(|target| integrations::generic_camera::camera_id(&target.id))
                .collect::<HashSet<_>>();
            state.discoveries.write().await.retain(|device| {
                device.protocol != "generic_camera" || addresses.contains(&device.address)
            });
        }
        if !config.enabled {
            *state.generic_camera_status.write().await = "disabled".into();
            if !state.generic_cameras.read().await.is_empty() {
                state.generic_cameras.write().await.clear();
                let _ = state.tx.send(RealtimeEvent::CamerasChanged);
            }
        } else if config.cameras.is_empty() {
            *state.generic_camera_status.write().await = "unconfigured".into();
            if !state.generic_cameras.read().await.is_empty() {
                state.generic_cameras.write().await.clear();
                let _ = state.tx.send(RealtimeEvent::CamerasChanged);
            }
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let mut cameras = Vec::with_capacity(config.cameras.len());
                let mut failures = 0;
                for target in &config.cameras {
                    let online = match integrations::generic_camera::request_snapshot(target).await
                    {
                        Ok(response) => {
                            drop(response);
                            true
                        }
                        Err(error) => {
                            failures += 1;
                            tracing::warn!(camera = %target.id, %error, "generic camera health check failed");
                            false
                        }
                    };
                    let id = integrations::generic_camera::camera_id(&target.id);
                    cameras.push(CameraDevice {
                        id: id.clone(),
                        name: target.name.clone(),
                        model: "Generic HTTP camera".into(),
                        integration: "generic_camera".into(),
                        online,
                        recording: false,
                        recording_mode: CameraRecordingMode::Never,
                        motion_detection: false,
                        firmware: None,
                        ip_address: None,
                        network_client_id: None,
                        connected_to: Some("Direct local HTTP".into()),
                        connected_to_id: None,
                        poe_power_w: None,
                        has_smart_detect: false,
                        has_package_camera: false,
                        has_speaker: false,
                        microphone_enabled: false,
                        last_seen: online.then(Utc::now),
                        channels: vec![CameraChannel {
                            id: 0,
                            name: "Snapshot".into(),
                            width: target.width,
                            height: target.height,
                            fps: target.fps,
                        }],
                    });
                    ingest_observations_with_metadata(
                        &state,
                        &id,
                        &target.name,
                        "generic_camera",
                        None,
                        Some("Generic".into()),
                        Some("HTTP camera".into()),
                        vec![
                            integrations::ObservedCapability {
                                name: None,
                                kind: CapabilityKind::CameraStream,
                                value: CapabilityValue::Text(format!("/api/cameras/{id}/snapshot")),
                                unit: None,
                                writable: false,
                                options: vec![],
                            },
                            integrations::ObservedCapability {
                                name: None,
                                kind: CapabilityKind::Connectivity,
                                value: CapabilityValue::Boolean(online),
                                unit: None,
                                writable: false,
                                options: vec![],
                            },
                        ],
                    )
                    .await;
                }
                let cameras_changed = *state.generic_cameras.read().await != cameras;
                *state.generic_cameras.write().await = cameras;
                *state.generic_camera_status.write().await = match failures {
                    0 => "connected",
                    count if count == config.cameras.len() => "error",
                    _ => "degraded",
                }
                .into();
                if cameras_changed {
                    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn rest_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().rest.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            let addresses = config
                .resources
                .iter()
                .map(|resource| integrations::rest::address(&resource.id))
                .collect::<HashSet<_>>();
            state
                .discoveries
                .write()
                .await
                .retain(|device| device.protocol != "rest" || addresses.contains(&device.address));
        }
        if !config.enabled {
            *state.rest_status.write().await = "disabled".into();
        } else if config.resources.is_empty() {
            *state.rest_status.write().await = "unconfigured".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let mut failures = 0;
                for resource in &config.resources {
                    match integrations::rest::poll(resource, config.timeout_seconds).await {
                        Ok(observations) => {
                            ingest_observations_with_metadata(
                                &state,
                                &integrations::rest::address(&resource.id),
                                &resource.name,
                                "rest",
                                None,
                                Some("REST".into()),
                                Some("JSON resource".into()),
                                observations,
                            )
                            .await;
                        }
                        Err(error) => {
                            failures += 1;
                            tracing::warn!(resource = %resource.id, %error, "REST resource poll failed");
                        }
                    }
                }
                *state.rest_status.write().await = match failures {
                    0 => "connected",
                    count if count == config.resources.len() => "error",
                    _ => "degraded",
                }
                .into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn nut_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().nut.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed {
            let addresses = config
                .devices
                .iter()
                .map(|device| integrations::nut::address(&device.id))
                .collect::<HashSet<_>>();
            state
                .discoveries
                .write()
                .await
                .retain(|device| device.protocol != "nut" || addresses.contains(&device.address));
        }
        if !config.enabled {
            *state.nut_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.nut_status.write().await = "unconfigured".into();
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let mut failures = 0;
                for device in &config.devices {
                    match integrations::nut::poll(device, config.timeout_seconds).await {
                        Ok(snapshot) => {
                            ingest_observations_with_metadata(
                                &state,
                                &integrations::nut::address(&device.id),
                                &device.name,
                                "nut",
                                None,
                                snapshot.manufacturer,
                                snapshot.model,
                                snapshot.observations,
                            )
                            .await;
                        }
                        Err(error) => {
                            failures += 1;
                            tracing::warn!(device = %device.id, %error, "NUT UPS poll failed");
                        }
                    }
                }
                *state.nut_status.write().await = match failures {
                    0 => "connected",
                    count if count == config.devices.len() => "error",
                    _ => "degraded",
                }
                .into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn moon_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().moon.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            *state.moon_status.write().await = "disabled".into();
            if changed {
                state
                    .discoveries
                    .write()
                    .await
                    .retain(|device| device.protocol != "moon");
            }
        } else {
            let due = changed
                || last_poll.is_none_or(|last| {
                    last.elapsed() >= std::time::Duration::from_secs(config.poll_seconds)
                });
            if due {
                last_poll = Some(Instant::now());
                let phase = integrations::moon::phase(chrono::Local::now().date_naive());
                ingest_observations_with_metadata(
                    &state,
                    "moon:local",
                    "Moon",
                    "moon",
                    None,
                    Some("Haven".into()),
                    Some("Local lunar calendar".into()),
                    vec![integrations::ObservedCapability {
                        name: None,
                        kind: CapabilityKind::Enumeration,
                        value: CapabilityValue::Text(phase.into()),
                        unit: None,
                        writable: false,
                        options: integrations::moon::PHASES
                            .iter()
                            .map(|phase| (*phase).into())
                            .collect(),
                    }],
                )
                .await;
                *state.moon_status.write().await = "connected".into();
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

async fn unifi_adapter(s: AppState) {
    loop {
        let config = s.config.load().unifi.clone();
        if !config.enabled {
            *s.unifi_status.write().await = "disabled".into();
            *s.protect_status.write().await = "disabled".into();
            *s.protect_management_access.write().await = ProtectManagementAccess::Unknown;
            s.network.write().await.status = "disabled".into();
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        match fetch_shared_unifi_snapshot(&s, &config).await {
            Ok(snapshot) => {
                *s.unifi_status.write().await = "connected".into();
                *s.protect_status.write().await = snapshot.protect_status;
                *s.protect_management_access.write().await = snapshot.protect_management_access;
                let network = snapshot.network;
                let poe_loads = {
                    let home = s.home.read().await;
                    build_poe_energy_loads(&home, &network, &snapshot.readings)
                };
                *s.network.write().await = network;
                *s.poe_loads.write().await = poe_loads;
                let _ = s.tx.send(RealtimeEvent::NetworkChanged);
                s.discoveries
                    .write()
                    .await
                    .retain(|device| device.protocol != "unifi");
                for reading in &snapshot.readings {
                    update_claimed_unifi_power(&s, reading).await;
                }
                let cameras_changed = *s.cameras.read().await != snapshot.cameras;
                *s.cameras.write().await = snapshot.cameras;
                if cameras_changed {
                    let _ = s.tx.send(RealtimeEvent::CamerasChanged);
                }
                reconcile_camera_events(&s, snapshot.camera_events).await;
            }
            Err(error) => {
                *s.unifi_status.write().await = "error".into();
                *s.protect_status.write().await = "unavailable".into();
                let mut network = s.network.write().await;
                network.status = "error".into();
                network.generated_at = Utc::now();
                tracing::warn!(%error, "UniFi network polling failed");
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn jellyfin_adapter(state: AppState) {
    let mut library_refreshed_at: Option<Instant> = None;
    let mut library_config: Option<config::JellyfinConfig> = None;
    loop {
        let config = state.config.load().jellyfin.clone();
        if library_config.as_ref() != Some(&config) {
            library_refreshed_at = None;
            library_config = Some(config.clone());
        }
        if !config.enabled {
            *state.jellyfin_status.write().await = "disabled".into();
            let mut media = state.media.write().await;
            media.status = "disabled".into();
            media.sessions.clear();
            media.updated_at = Utc::now();
            state.media_library.write().await.clear();
            state.jellyfin_initialized.store(false, Ordering::Release);
            drop(media);
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        match fetch_jellyfin_overview(&config).await {
            Ok(overview) => {
                let previous = state.media.read().await.clone();
                let initialized = state.jellyfin_initialized.swap(true, Ordering::AcqRel);
                let changed = previous.status != overview.status
                    || previous.server_name != overview.server_name
                    || previous.version != overview.version
                    || previous.sessions != overview.sessions;
                *state.media.write().await = overview.clone();
                *state.jellyfin_status.write().await = "connected".into();
                if changed {
                    let _ = state.tx.send(RealtimeEvent::MediaChanged);
                }
                if initialized {
                    evaluate_media_changes(&state, &previous.sessions, &overview.sessions).await;
                }
                if library_refreshed_at.is_none_or(|refreshed| refreshed.elapsed().as_secs() >= 300)
                {
                    match fetch_jellyfin_library(&config).await {
                        Ok(library) => {
                            let changed = *state.media_library.read().await != library;
                            *state.media_library.write().await = library;
                            library_refreshed_at = Some(Instant::now());
                            if changed {
                                let _ = state.tx.send(RealtimeEvent::MediaChanged);
                            }
                        }
                        Err(error) => {
                            tracing::warn!(%error, "Jellyfin library refresh failed");
                        }
                    }
                }
            }
            Err(error) => {
                *state.jellyfin_status.write().await = "error".into();
                let mut media = state.media.write().await;
                media.status = "error".into();
                media.updated_at = Utc::now();
                tracing::warn!(%error, "Jellyfin polling failed");
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn fetch_jellyfin_library(config: &config::JellyfinConfig) -> anyhow::Result<Vec<MediaItem>> {
    let base = config.base_url.trim_end_matches('/');
    let response = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()?
        .get(format!("{base}/Items"))
        .header("X-Emby-Token", config.api_key.trim())
        .query(&[
            ("Recursive", "true"),
            ("IncludeItemTypes", "Movie,Series,Episode,Audio,MusicAlbum"),
            (
                "Fields",
                "PrimaryImageAspectRatio,RunTimeTicks,ProductionYear,CommunityRating,SeriesName,SeasonName",
            ),
            ("SortBy", "DateCreated"),
            ("SortOrder", "Descending"),
            ("Limit", "60"),
        ])
        .send()
        .await?;
    anyhow::ensure!(
        response.status().is_success(),
        "Jellyfin rejected the library request"
    );
    integrations::jellyfin::parse_library(&response.bytes().await?)
}

async fn fetch_jellyfin_overview(config: &config::JellyfinConfig) -> anyhow::Result<MediaOverview> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()?;
    let base = config.base_url.trim_end_matches('/');
    let system = client
        .get(format!("{base}/System/Info"))
        .header("X-Emby-Token", config.api_key.trim())
        .send()
        .await?;
    anyhow::ensure!(
        system.status().is_success(),
        "Jellyfin rejected the system request"
    );
    let sessions = client
        .get(format!("{base}/Sessions"))
        .header("X-Emby-Token", config.api_key.trim())
        .send()
        .await?;
    anyhow::ensure!(
        sessions.status().is_success(),
        "Jellyfin rejected the sessions request"
    );
    integrations::jellyfin::parse_overview(&system.bytes().await?, &sessions.bytes().await?)
}

async fn evaluate_media_changes(
    state: &AppState,
    previous: &[MediaSession],
    current: &[MediaSession],
) {
    for session in current {
        let previous_state = previous
            .iter()
            .find(|candidate| candidate.id == session.id)
            .map(|candidate| &candidate.state)
            .unwrap_or(&MediaPlaybackState::Stopped);
        if previous_state != &session.state {
            evaluate_media_transition(state, session, previous_state).await;
        }
    }
    for session in previous.iter().filter(|session| {
        session.state != MediaPlaybackState::Stopped
            && !current.iter().any(|candidate| candidate.id == session.id)
    }) {
        let mut stopped = session.clone();
        stopped.state = MediaPlaybackState::Stopped;
        evaluate_media_transition(state, &stopped, &session.state).await;
    }
}

struct UnifiSnapshot {
    readings: Vec<integrations::unifi::PoeReading>,
    network: NetworkOverview,
    cameras: Vec<CameraDevice>,
    camera_events: Vec<CameraEvent>,
    protect_status: String,
    protect_management_access: ProtectManagementAccess,
}

async fn reconcile_camera_events(state: &AppState, mut incoming: Vec<CameraEvent>) {
    incoming.sort_by_key(|event| event.started_at);
    if incoming.len() > 500 {
        incoming.drain(..incoming.len() - 500);
    }
    let previous = state
        .camera_events
        .read()
        .await
        .iter()
        .map(|event| (event.id.clone(), event.clone()))
        .collect::<HashMap<_, _>>();
    let initialized = state
        .protect_events_initialized
        .swap(true, Ordering::AcqRel);
    let new_events = incoming
        .iter()
        .filter(|event| !previous.contains_key(&event.id))
        .cloned()
        .collect::<Vec<_>>();
    let changed = incoming
        .iter()
        .any(|event| previous.get(&event.id) != Some(event))
        || previous.len() != incoming.len();
    *state.camera_events.write().await = incoming.into();

    if let Some(pool) = &state.pool {
        let stored_events = state
            .camera_events
            .read()
            .await
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        for event in &stored_events {
            let kind = serde_json::to_value(&event.kind)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "system".into());
            let detections = serde_json::to_value(&event.detections)
                .unwrap_or_else(|_| serde_json::Value::Array(vec![]));
            if let Err(error) = sqlx::query(
                "INSERT INTO camera_events (id,camera_id,camera_name,kind,detections,score,started_at,ended_at,has_thumbnail,has_clip,source_type) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT (id) DO UPDATE SET camera_name=EXCLUDED.camera_name,kind=EXCLUDED.kind,detections=EXCLUDED.detections,score=EXCLUDED.score,ended_at=EXCLUDED.ended_at,has_thumbnail=EXCLUDED.has_thumbnail,has_clip=EXCLUDED.has_clip,source_type=EXCLUDED.source_type",
            )
            .bind(&event.id)
            .bind(&event.camera_id)
            .bind(&event.camera_name)
            .bind(kind)
            .bind(detections)
            .bind(event.score)
            .bind(event.started_at)
            .bind(event.ended_at)
            .bind(event.has_thumbnail)
            .bind(event.has_clip)
            .bind(&event.source_type)
            .execute(pool)
            .await
            {
                tracing::warn!(%error, event_id = %event.id, "camera event persistence failed");
            }
        }
    }

    if changed {
        let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    }
    if initialized {
        for event in new_events {
            let _ = state.tx.send(RealtimeEvent::CameraEventCreated {
                event: event.clone(),
            });
            evaluate_camera_event(state, &event).await;
        }
    }
}

#[cfg(test)]
async fn fetch_unifi_snapshot(config: &config::UnifiConfig) -> anyhow::Result<UnifiSnapshot> {
    // UniFi's supported Integration API does not currently publish per-port
    // wattage. These local controller paths are deliberately isolated here so
    // a controller update cannot leak protocol changes into Haven's domain.
    let (client, base) = authenticated_unifi_client(config).await?;
    fetch_unifi_snapshot_with_client(config, &client, &base).await
}

async fn fetch_shared_unifi_snapshot(
    state: &AppState,
    config: &config::UnifiConfig,
) -> anyhow::Result<UnifiSnapshot> {
    let (client, base) = shared_authenticated_unifi_client(state, config).await?;
    let result = fetch_unifi_snapshot_with_client(config, &client, &base).await;
    if result.is_err() {
        *state.unifi_session.lock().await = None;
    }
    result
}

async fn fetch_unifi_snapshot_with_client(
    config: &config::UnifiConfig,
    client: &reqwest::Client,
    base: &str,
) -> anyhow::Result<UnifiSnapshot> {
    let device_payload = fetch_unifi_payload(client, base, config, "device").await?;
    let client_payload = fetch_unifi_payload(client, base, config, "sta").await?;
    let readings = integrations::unifi::parse_poe_readings(&device_payload)?;
    let network_data = integrations::unifi::parse_network_data(&device_payload, &client_payload)?;
    let total_poe_power_w = network_data
        .devices
        .iter()
        .map(|device| device.poe_power_w)
        .sum();
    let download_bps = network_data
        .clients
        .iter()
        .map(|client| client.download_bps)
        .sum();
    let upload_bps = network_data
        .clients
        .iter()
        .map(|client| client.upload_bps)
        .sum();
    let network = NetworkOverview {
        generated_at: Utc::now(),
        status: "connected".into(),
        devices: network_data.devices,
        clients: network_data.clients,
        total_poe_power_w,
        download_bps,
        upload_bps,
    };
    let (cameras, protect_status, protect_management_access) = if config.protect_enabled {
        let mut request = client
            .get(format!("{base}/proxy/protect/api/bootstrap"))
            .header(reqwest::header::ACCEPT, "application/json");
        if !config.api_key.trim().is_empty() {
            request = request.header("X-API-Key", config.api_key.trim());
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => {
                let payload = response.bytes().await?;
                let access = integrations::unifi_protect::parse_management_access(&payload)
                    .unwrap_or(ProtectManagementAccess::Unknown);
                match integrations::unifi_protect::parse_cameras(&payload, &network) {
                    Ok(cameras) => (cameras, "connected".into(), access),
                    Err(error) => {
                        tracing::warn!(%error, "UniFi Protect camera parsing failed");
                        (vec![], "error".into(), ProtectManagementAccess::Unknown)
                    }
                }
            }
            Ok(response) => {
                tracing::warn!(status = %response.status(), "UniFi Protect is unavailable");
                (
                    vec![],
                    "unavailable".into(),
                    ProtectManagementAccess::Unknown,
                )
            }
            Err(error) => {
                tracing::warn!(%error, "UniFi Protect polling failed");
                (
                    vec![],
                    "unavailable".into(),
                    ProtectManagementAccess::Unknown,
                )
            }
        }
    } else {
        (vec![], "disabled".into(), ProtectManagementAccess::Unknown)
    };
    let camera_events = if protect_status == "connected" {
        let end = Utc::now() + Duration::minutes(1);
        let start = end - Duration::hours(24);
        let mut request = client
            .get(format!("{base}/proxy/protect/api/events"))
            .query(&[
                ("start", start.timestamp_millis().to_string()),
                ("end", end.timestamp_millis().to_string()),
                ("limit", "500".into()),
            ]);
        if !config.api_key.trim().is_empty() {
            request = request.header("X-API-Key", config.api_key.trim());
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => {
                let payload = response.bytes().await?;
                match integrations::unifi_protect::parse_events(&payload, &cameras) {
                    Ok(events) => events,
                    Err(error) => {
                        tracing::warn!(%error, "UniFi Protect event parsing failed");
                        vec![]
                    }
                }
            }
            Ok(response) => {
                tracing::warn!(status = %response.status(), "UniFi Protect events are unavailable");
                vec![]
            }
            Err(error) => {
                tracing::warn!(%error, "UniFi Protect event polling failed");
                vec![]
            }
        }
    } else {
        vec![]
    };
    Ok(UnifiSnapshot {
        readings,
        network,
        cameras,
        camera_events,
        protect_status,
        protect_management_access,
    })
}

async fn shared_authenticated_unifi_client(
    state: &AppState,
    config: &config::UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    cached_authenticated_unifi_client(&state.unifi_session, config).await
}

async fn cached_authenticated_unifi_client(
    cache: &Mutex<Option<UnifiSession>>,
    config: &config::UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    let mut session = cache.lock().await;
    if let Some(current) = session.as_ref()
        && current.config == *config
    {
        return Ok((current.client.clone(), current.base.clone()));
    }
    let (client, base) = authenticated_unifi_client(config).await?;
    *session = Some(UnifiSession {
        config: config.clone(),
        client: client.clone(),
        base: base.clone(),
    });
    Ok((client, base))
}

async fn authenticated_unifi_client(
    config: &config::UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .cookie_store(true)
        .danger_accept_invalid_certs(!config.verify_tls)
        .build()?;
    let base = config.base_url.trim_end_matches('/').to_owned();

    if !config.username.trim().is_empty() {
        let credentials = serde_json::json!({
            "username": config.username,
            "password": config.password,
            "remember": true
        });
        let primary = client
            .post(format!("{base}/api/auth/login"))
            .json(&credentials)
            .send()
            .await?;
        if !primary.status().is_success() {
            let legacy = client
                .post(format!("{base}/api/login"))
                .json(&credentials)
                .send()
                .await?;
            anyhow::ensure!(legacy.status().is_success(), "UniFi login was rejected");
        }
    }

    Ok((client, base))
}

async fn update_claimed_unifi_power(state: &AppState, reading: &integrations::unifi::PoeReading) {
    let address = reading.address();
    let timestamp = Utc::now();
    let target = {
        let mut home = state.home.write().await;
        refresh_claimed_unifi_heartbeat(&mut home, &address, timestamp)
    };
    if let Some((device_id, capability_id, recovered, device_name)) = target {
        clear_resolved_unavailable_activity(state, &device_name).await;
        if recovered {
            let _ = state.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id,
                available: true,
                timestamp,
            });
            record_availability_event(state, device_id, true, "unifi", timestamp).await;
            record_activity(
                state,
                "system",
                format!("{device_name} is available again"),
                "A fresh UniFi telemetry update arrived.".into(),
                "Live power monitoring has resumed.".into(),
            )
            .await;
        }
        if let Some(capability_id) = capability_id {
            let _ = apply_event(
                state,
                device_id,
                capability_id,
                CapabilityValue::Number(reading.power_w),
                "unifi",
            )
            .await;
        }
    }
}

async fn clear_resolved_unavailable_activity(state: &AppState, device_name: &str) {
    let mut activity = state.activity.write().await;
    remove_resolved_unavailable_activity(&mut activity, device_name);
}

fn remove_resolved_unavailable_activity(activity: &mut VecDeque<ActivityEntry>, device_name: &str) {
    let unavailable_title = format!("{device_name} is unavailable");
    activity.retain(|entry| entry.title != unavailable_title);
}

fn refresh_claimed_unifi_heartbeat(
    home: &mut Home,
    address: &str,
    timestamp: chrono::DateTime<Utc>,
) -> Option<(Uuid, Option<Uuid>, bool, String)> {
    home.rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .find(|device| device.metadata.address.as_deref() == Some(address))
        .map(|device| {
            let recovered = !device.available;
            device.available = true;
            device.metadata.last_seen = Some(timestamp);
            let capability_id = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Power)
                .map(|capability| capability.id);
            (device.id, capability_id, recovered, device.name.clone())
        })
}

fn build_poe_energy_loads(
    home: &Home,
    network: &NetworkOverview,
    readings: &[integrations::unifi::PoeReading],
) -> Vec<PoeEnergyLoad> {
    let room = home
        .rooms
        .iter()
        .find(|room| room.name.eq_ignore_ascii_case("lounge"))
        .or_else(|| {
            home.rooms
                .iter()
                .find(|room| !room.name.eq_ignore_ascii_case("outside"))
        });
    let Some(room) = room else {
        return vec![];
    };
    readings
        .iter()
        .filter(|reading| reading.power_w > 0.05)
        .map(|reading| {
            let name = network
                .devices
                .iter()
                .find(|device| normalize_unifi_identity(&device.id) == reading.switch_id)
                .and_then(|device| {
                    device
                        .ports
                        .iter()
                        .find(|port| port.index == reading.port_index)
                })
                .and_then(|port| port.client_name.clone())
                .unwrap_or_else(|| reading.name.clone());
            let address = reading.address();
            PoeEnergyLoad {
                id: Uuid::new_v5(&Uuid::NAMESPACE_URL, address.as_bytes()),
                address,
                name,
                power_w: reading.power_w,
                room_id: room.id,
                room_name: room.name.clone(),
            }
        })
        .collect()
}

fn normalize_unifi_identity(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

async fn fetch_unifi_payload(
    client: &reqwest::Client,
    base: &str,
    config: &config::UnifiConfig,
    resource: &str,
) -> anyhow::Result<Vec<u8>> {
    let paths = [
        format!("/proxy/network/api/s/{}/stat/{resource}", config.site),
        format!("/api/s/{}/stat/{resource}", config.site),
    ];
    let mut last_error = None;
    for path in paths {
        let mut request = client
            .get(format!("{base}{path}"))
            .header(reqwest::header::ACCEPT, "application/json");
        if !config.api_key.trim().is_empty() {
            request = request.header("X-API-Key", config.api_key.trim());
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => {
                return Ok(response.bytes().await?.to_vec());
            }
            Ok(response) => {
                last_error = Some(anyhow::anyhow!(
                    "UniFi {resource} statistics returned HTTP {}",
                    response.status(),
                ));
            }
            Err(error) => last_error = Some(error.into()),
        }
    }
    Err(last_error
        .unwrap_or_else(|| anyhow::anyhow!("UniFi {resource} statistics were unavailable")))
}

async fn availability_monitor(s: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(10));
    loop {
        tick.tick().await;
        let now = Utc::now();
        let timeout = s.config.load().devices.availability_timeout_seconds;
        let unavailable = {
            let mut home = s.home.write().await;
            home.rooms
                .iter_mut()
                .flat_map(|room| &mut room.devices)
                .filter_map(|device| {
                    let stale = device.available
                        && device
                            .metadata
                            .last_seen
                            .is_some_and(|last_seen| is_device_stale(last_seen, now, timeout));
                    if stale {
                        device.available = false;
                        Some((device.id, device.name.clone()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        for (device_id, name) in unavailable {
            let _ = s.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
                device_id,
                available: false,
                timestamp: now,
            });
            record_availability_event(&s, device_id, false, "availability_monitor", now).await;
            record_activity(
                &s,
                "system",
                format!("{name} is unavailable"),
                format!("No update arrived for {timeout} seconds."),
                "Haven will reconnect automatically when the device reports again.".into(),
            )
            .await;
        }
    }
}

async fn record_availability_event(
    state: &AppState,
    device_id: Uuid,
    available: bool,
    source: &str,
    timestamp: chrono::DateTime<Utc>,
) {
    persist_device_timeline(
        state,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id,
            event_type: "device_availability_changed".into(),
            capability_id: None,
            capability_name: None,
            value: Some(CapabilityValue::Boolean(available)),
            source: source.into(),
            timestamp,
        },
    )
    .await;
}

fn is_device_stale(
    last_seen: chrono::DateTime<Utc>,
    now: chrono::DateTime<Utc>,
    timeout_seconds: i64,
) -> bool {
    now - last_seen > Duration::seconds(timeout_seconds)
}

async fn virtual_device_engine(s: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(4));
    let mut n = 0f64;
    loop {
        tick.tick().await;
        n += 1.0;
        let targets: Vec<(Uuid, Uuid, f64)> = {
            let h = s.home.read().await;
            let load_power_w = h
                .rooms
                .iter()
                .flat_map(|room| &room.devices)
                .filter(|device| device.metadata.energy_role == Some(EnergyRole::Load))
                .map(|device| load_power_for_virtual_balance(device, n))
                .sum::<f64>();
            let solar_w = (((n / 34.0).sin() + 0.28).max(0.0) * 920.0).min(1_850.0);
            let battery_w = if solar_w > load_power_w + 160.0 {
                -(solar_w - load_power_w).min(430.0)
            } else {
                (load_power_w - solar_w).clamp(0.0, 320.0)
            };
            let grid_w = load_power_w - solar_w - battery_w;
            h.rooms
                .iter()
                .flat_map(|r| {
                    r.devices
                        .iter()
                        .filter(|device| device_is_virtual(device))
                        .flat_map(move |d| {
                            d.capabilities.iter().filter_map(move |c| {
                                if matches!(c.kind, CapabilityKind::Temperature) {
                                    let base = if r.name == "Outside" {
                                        14.8
                                    } else if r.name == "Bathroom" {
                                        23.1
                                    } else {
                                        22.0
                                    };
                                    Some((d.id, c.id, base + (n / 18.0).sin() * 0.7))
                                } else if matches!(c.kind, CapabilityKind::Humidity) {
                                    let base = if r.name == "Bathroom" {
                                        55.0 + if (n as i64 % 90) > 65 { 22.0 } else { 0.0 }
                                    } else {
                                        47.0
                                    };
                                    Some((d.id, c.id, base + (n / 11.0).sin() * 2.0))
                                } else if matches!(c.kind, CapabilityKind::Power) {
                                    let watts = match d.metadata.energy_role {
                                        Some(EnergyRole::Solar) => solar_w,
                                        Some(EnergyRole::Battery) => battery_w,
                                        Some(EnergyRole::Grid) => grid_w,
                                        _ => virtual_load_power(d, n),
                                    };
                                    let value = if c.unit.as_deref() == Some("kW") {
                                        watts / 1_000.0
                                    } else {
                                        watts
                                    };
                                    Some((d.id, c.id, value))
                                } else if matches!(c.kind, CapabilityKind::Energy) {
                                    let watts = match d.metadata.energy_role {
                                        Some(EnergyRole::Solar) => solar_w,
                                        Some(EnergyRole::Grid) => grid_w.max(0.0),
                                        _ => virtual_load_power(d, n),
                                    };
                                    let current = c.value.number().unwrap_or_default();
                                    Some((d.id, c.id, current + watts.max(0.0) * 4.0 / 3_600_000.0))
                                } else if matches!(c.kind, CapabilityKind::Battery) {
                                    Some((d.id, c.id, 68.0 + (n / 80.0).sin() * 8.0))
                                } else if matches!(c.kind, CapabilityKind::EnergyStorage) {
                                    Some((d.id, c.id, (68.0 + (n / 80.0).sin() * 8.0) * 0.135))
                                } else {
                                    None
                                }
                            })
                        })
                })
                .collect()
        };
        for (d, c, v) in targets {
            let _ = apply_event(
                &s,
                d,
                c,
                CapabilityValue::Number((v * 100.0).round() / 100.0),
                "virtual",
            )
            .await;
        }
        if n as i64 % 90 == 0 {
            let doorbell = {
                let home = s.home.read().await;
                home.rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .find(|device| device.name == "Doorbell")
                    .and_then(|device| {
                        device
                            .capabilities
                            .iter()
                            .find(|capability| capability.kind == CapabilityKind::ButtonEvent)
                            .map(|capability| (device.id, capability.id))
                    })
            };
            if let Some((device_id, capability_id)) = doorbell {
                let _ = apply_event(
                    &s,
                    device_id,
                    capability_id,
                    CapabilityValue::Text("press".into()),
                    "virtual",
                )
                .await;
            }
        }
    }
}

async fn helper_clock_engine(state: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));
    let mut seconds = 0u64;
    loop {
        tick.tick().await;
        seconds = seconds.wrapping_add(1);
        let (scheduled, timers) = helper_clock_targets(&state, seconds.is_multiple_of(15)).await;
        for (device_id, capability_id, value) in scheduled {
            let _ = apply_event(&state, device_id, capability_id, value, "helper_clock").await;
        }
        for timer in timers {
            let (remaining, finished) = helpers::timer_step(timer.remaining, timer.duration);
            let _ = apply_event(
                &state,
                timer.device_id,
                timer.remaining_id,
                CapabilityValue::Number(remaining),
                "timer",
            )
            .await;
            if finished {
                let _ = apply_event(
                    &state,
                    timer.device_id,
                    timer.state_id,
                    CapabilityValue::Text("idle".into()),
                    "timer",
                )
                .await;
            }
        }
    }
}

struct TimerTick {
    device_id: Uuid,
    state_id: Uuid,
    remaining_id: Uuid,
    remaining: f64,
    duration: f64,
}

async fn helper_clock_targets(
    state: &AppState,
    refresh_scheduled: bool,
) -> (Vec<(Uuid, Uuid, CapabilityValue)>, Vec<TimerTick>) {
    let home = state.home.read().await;
    let current = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .map(|capability| (capability.id, capability.value.clone()))
        .collect::<HashMap<_, _>>();
    let mut scheduled = vec![];
    let mut timers = vec![];
    for device in home.rooms.iter().flat_map(|room| &room.devices) {
        let Some(definition) = device.metadata.helper.as_ref() else {
            continue;
        };
        if definition.kind == HelperKind::Timer {
            let state_capability = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Enumeration);
            let remaining_capability = definition.output_capability_id.and_then(|id| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == id)
            });
            if let (Some(state_capability), Some(remaining_capability)) =
                (state_capability, remaining_capability)
                && matches!(&state_capability.value, CapabilityValue::Text(value) if value == "active")
                && let Some(remaining) = remaining_capability.value.number()
            {
                timers.push(TimerTick {
                    device_id: device.id,
                    state_id: state_capability.id,
                    remaining_id: remaining_capability.id,
                    remaining,
                    duration: definition.lower.unwrap_or(300.0),
                });
            }
            continue;
        }
        if refresh_scheduled
            && matches!(
                definition.kind,
                HelperKind::TimesOfDay
                    | HelperKind::Workday
                    | HelperKind::Holiday
                    | HelperKind::Random
            )
            && let Some(capability) = definition
                .output_capability_id
                .and_then(|id| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| capability.id == id)
                })
                .or_else(|| device.capabilities.first())
            && let Some(value) = helpers::evaluate(definition, &current, &HashMap::new())
            && !capability_values_equal(&capability.value, &value)
        {
            scheduled.push((device.id, capability.id, value));
        }
    }
    (scheduled, timers)
}

fn device_is_virtual(device: &Device) -> bool {
    device.metadata.integration.as_deref() == Some("virtual")
}

fn load_power_for_virtual_balance(device: &Device, n: f64) -> f64 {
    if device_is_virtual(device) {
        virtual_load_power(device, n)
    } else {
        capability_number(device, CapabilityKind::Power)
            .map(|(capability, value)| power_in_watts(capability, value))
            .unwrap_or_default()
    }
}

fn virtual_load_power(device: &Device, n: f64) -> f64 {
    match device.name.as_str() {
        "Refrigerator" => 94.0 + (n / 7.0).sin() * 18.0,
        "Network Rack" => 72.0 + (n / 13.0).sin() * 5.0,
        "Entertainment" => 38.0 + (n / 9.0).sin() * 4.0,
        _ => {
            let active = device.capabilities.iter().any(|capability| {
                matches!(
                    capability.kind,
                    CapabilityKind::Switch | CapabilityKind::Fan
                ) && capability.value.boolean() == Some(true)
            });
            if !active {
                return 0.3;
            }
            let brightness = capability_number(device, CapabilityKind::Brightness)
                .map(|(_, value)| value / 100.0)
                .unwrap_or(1.0);
            let maximum = if device.name.contains("Fan") {
                34.0
            } else if device.name.contains("Ceiling") {
                28.0
            } else if device.name.contains("Backlight") {
                12.0
            } else {
                18.0
            };
            1.2 + maximum * brightness.max(0.15)
        }
    }
}
async fn evaluate_transition(
    s: &AppState,
    cap: Uuid,
    previous: &CapabilityValue,
    current: &CapabilityValue,
) {
    let autos = s.automations.read().await.clone();
    for automation in autos {
        let candidate = {
            let mut memories = s.automation_trigger_memory.lock().await;
            let memory = memories.entry(automation.id).or_default();
            policy_trigger_candidate(&automation, cap, previous, current, memory)
        };
        let Some(candidate_token) = candidate else {
            continue;
        };
        let reason = format!(
            "Its monitored value changed from {} to {}{}.",
            capability_value_label(previous),
            capability_value_label(current),
            if automation.policy.for_seconds > 0 {
                format!(
                    " and remained there for {} seconds",
                    automation.policy.for_seconds
                )
            } else {
                String::new()
            }
        );
        let state = s.clone();
        tokio::spawn(async move {
            confirm_and_dispatch_transition(&state, automation, candidate_token, cap, reason).await;
        });
    }
}

fn policy_trigger_candidate(
    automation: &Automation,
    capability_id: Uuid,
    previous: &CapabilityValue,
    current: &CapabilityValue,
    memory: &mut AutomationTriggerMemory,
) -> Option<Uuid> {
    if !automation.enabled {
        return None;
    }
    let candidate = match &automation.trigger {
        AutomationTrigger::NumericAbove {
            capability_id: expected,
            value: threshold,
        } if *expected == capability_id => {
            let (Some(previous), Some(current)) = (previous.number(), current.number()) else {
                return None;
            };
            if !memory.initialized {
                memory.initialized = true;
                memory.armed = previous <= *threshold;
            }
            if current <= *threshold - automation.policy.hysteresis {
                memory.armed = true;
            }
            if current <= *threshold {
                memory.pending_token = None;
            }
            current > *threshold && memory.armed
        }
        AutomationTrigger::NumericBelow {
            capability_id: expected,
            value: threshold,
        } if *expected == capability_id => {
            let (Some(previous), Some(current)) = (previous.number(), current.number()) else {
                return None;
            };
            if !memory.initialized {
                memory.initialized = true;
                memory.armed = previous >= *threshold;
            }
            if current >= *threshold + automation.policy.hysteresis {
                memory.armed = true;
            }
            if current >= *threshold {
                memory.pending_token = None;
            }
            current < *threshold && memory.armed
        }
        AutomationTrigger::BooleanBecameTrue {
            capability_id: expected,
        } if *expected == capability_id => {
            if current.boolean() == Some(false) {
                memory.armed = true;
                memory.pending_token = None;
            }
            previous.boolean() == Some(false)
                && current.boolean() == Some(true)
                && (!memory.initialized || memory.armed)
        }
        AutomationTrigger::BooleanBecameFalse {
            capability_id: expected,
        } if *expected == capability_id => {
            if current.boolean() == Some(true) {
                memory.armed = true;
                memory.pending_token = None;
            }
            previous.boolean() == Some(true)
                && current.boolean() == Some(false)
                && (!memory.initialized || memory.armed)
        }
        _ => trigger_matches(
            &automation.trigger,
            automation.enabled,
            capability_id,
            previous,
            current,
        ),
    };
    memory.initialized = true;
    if !candidate {
        return None;
    }
    memory.armed = false;
    let token = Uuid::new_v4();
    memory.pending_token = (automation.policy.for_seconds > 0).then_some(token);
    Some(token)
}

async fn confirm_and_dispatch_transition(
    s: &AppState,
    automation: Automation,
    candidate_token: Uuid,
    capability_id: Uuid,
    reason: String,
) {
    if automation.policy.for_seconds > 0 {
        tokio::time::sleep(std::time::Duration::from_secs(
            automation.policy.for_seconds,
        ))
        .await;
        let still_pending = s
            .automation_trigger_memory
            .lock()
            .await
            .get(&automation.id)
            .is_some_and(|memory| memory.pending_token == Some(candidate_token));
        if !still_pending
            || !trigger_is_currently_active(s, &automation.trigger, capability_id).await
        {
            return;
        }
        if let Some(memory) = s
            .automation_trigger_memory
            .lock()
            .await
            .get_mut(&automation.id)
        {
            memory.pending_token = None;
        }
    }
    if automation_in_cooldown(&automation, Utc::now())
        || !conditions_match(s, &automation.conditions).await
    {
        return;
    }
    dispatch_automation(s, &automation, "state_transition", &reason).await;
}

async fn trigger_is_currently_active(
    s: &AppState,
    trigger: &AutomationTrigger,
    capability_id: Uuid,
) -> bool {
    let current = s
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .find(|capability| capability.id == capability_id)
        .map(|capability| capability.value.clone());
    match (trigger, current) {
        (
            AutomationTrigger::NumericAbove {
                capability_id: expected,
                value,
            },
            Some(CapabilityValue::Number(current)),
        ) => *expected == capability_id && current > *value,
        (
            AutomationTrigger::NumericBelow {
                capability_id: expected,
                value,
            },
            Some(CapabilityValue::Number(current)),
        ) => *expected == capability_id && current < *value,
        (
            AutomationTrigger::BooleanBecameTrue {
                capability_id: expected,
            },
            Some(CapabilityValue::Boolean(current)),
        ) => *expected == capability_id && current,
        (
            AutomationTrigger::BooleanBecameFalse {
                capability_id: expected,
            },
            Some(CapabilityValue::Boolean(current)),
        ) => *expected == capability_id && !current,
        _ => false,
    }
}

async fn evaluate_household_mode_transition(
    s: &AppState,
    previous: &HouseholdMode,
    current: &HouseholdMode,
) {
    if previous == current {
        return;
    }
    let automations = s.automations.read().await.clone();
    for automation in automations.into_iter().filter(|automation| {
        household_mode_trigger_matches(&automation.trigger, automation.enabled, previous, current)
    }) {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(s, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = s
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let state = s.clone();
        let reason = format!("Household mode changed from {previous:?} to {current:?}.");
        tokio::spawn(async move {
            dispatch_automation(&state, &automation, "household_mode", &reason).await;
        });
    }
}

async fn evaluate_camera_event(s: &AppState, event: &CameraEvent) {
    let automations = s.automations.read().await.clone();
    for automation in automations.into_iter().filter(|automation| {
        camera_event_trigger_matches(&automation.trigger, automation.enabled, event)
    }) {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(s, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = s
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let state = s.clone();
        let camera = event.camera_name.as_deref().unwrap_or("A camera");
        let reason = if event.detections.is_empty() {
            format!("{camera} reported a {:?} event.", event.kind)
        } else {
            format!(
                "{camera} detected {}.",
                event
                    .detections
                    .iter()
                    .map(|detection| format!("{detection:?}").to_lowercase())
                    .collect::<Vec<_>>()
                    .join(" and ")
            )
        };
        tokio::spawn(async move {
            dispatch_automation(&state, &automation, "camera_event", &reason).await;
        });
    }
}

fn camera_event_trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    event: &CameraEvent,
) -> bool {
    enabled
        && matches!(
            trigger,
            AutomationTrigger::CameraEvent {
                camera_id,
                kind,
                detection,
            } if camera_id
                .as_deref()
                .is_none_or(|camera_id| event.camera_id.as_deref() == Some(camera_id))
                && kind.as_ref().is_none_or(|kind| kind == &event.kind)
                && detection
                    .as_ref()
                    .is_none_or(|detection| event.detections.contains(detection))
        )
}

async fn evaluate_media_transition(
    state: &AppState,
    session: &MediaSession,
    previous: &MediaPlaybackState,
) {
    let automations = state.automations.read().await.clone();
    for automation in automations.into_iter().filter(|automation| {
        media_trigger_matches(&automation.trigger, automation.enabled, session, previous)
    }) {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(state, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = state
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let app_state = state.clone();
        let reason = match session.title.as_deref() {
            Some(title) => format!(
                "{} changed from {previous:?} to {:?} while playing {title}.",
                session.device_name, session.state
            ),
            None => format!(
                "{} changed from {previous:?} to {:?}.",
                session.device_name, session.state
            ),
        };
        tokio::spawn(async move {
            dispatch_automation(&app_state, &automation, "media_playback", &reason).await;
        });
    }
}

fn media_trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    session: &MediaSession,
    previous: &MediaPlaybackState,
) -> bool {
    enabled
        && previous != &session.state
        && matches!(
            trigger,
            AutomationTrigger::MediaPlayback { device_name, state }
                if state == &session.state
                    && device_name.as_deref().is_none_or(|expected| {
                        expected.eq_ignore_ascii_case(&session.device_name)
                    })
        )
}

fn household_mode_trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    previous: &HouseholdMode,
    current: &HouseholdMode,
) -> bool {
    enabled
        && previous != current
        && matches!(
            trigger,
            AutomationTrigger::HouseholdModeChanged { mode } if mode == current
        )
}

fn capability_value_label(value: &CapabilityValue) -> String {
    match value {
        CapabilityValue::Number(value) => format!("{value:.1}"),
        CapabilityValue::Boolean(value) => value.to_string(),
        CapabilityValue::Text(value) => value.clone(),
        CapabilityValue::TextList(values) => values.join(", "),
    }
}

fn automation_in_cooldown(automation: &Automation, now: chrono::DateTime<Utc>) -> bool {
    automation.last_run.is_some_and(|last_run| {
        now - last_run < Duration::seconds(automation.cooldown_seconds as i64)
    })
}

async fn automation_engine(s: AppState, mut transitions: mpsc::UnboundedReceiver<StateTransition>) {
    while let Some(transition) = transitions.recv().await {
        evaluate_transition(
            &s,
            transition.capability_id,
            &transition.previous,
            &transition.current,
        )
        .await;
    }
}

async fn conditions_match(s: &AppState, conditions: &[AutomationCondition]) -> bool {
    let home = s.home.read().await;
    let mode = s.context.read().await.mode.clone();
    let now = Utc::now();
    let household = s.config.load().household.clone();
    conditions.iter().all(|condition| match condition {
        AutomationCondition::Comparison {
            capability_id,
            operator,
            value,
        } => {
            let current = home
                .rooms
                .iter()
                .flat_map(|room| &room.devices)
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.id == *capability_id)
                .map(|capability| &capability.value);
            match (current, operator, value) {
                (
                    Some(CapabilityValue::Number(left)),
                    ComparisonOperator::GreaterThan,
                    CapabilityValue::Number(right),
                ) => left > right,
                (
                    Some(CapabilityValue::Number(left)),
                    ComparisonOperator::LessThan,
                    CapabilityValue::Number(right),
                ) => left < right,
                (Some(left), ComparisonOperator::Equal, right) => left == right,
                (Some(left), ComparisonOperator::NotEqual, right) => left != right,
                _ => false,
            }
        }
        AutomationCondition::CapabilityComparison {
            left_capability_id,
            operator,
            right_capability_id,
            margin,
        } => {
            let value = |id| {
                home.rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .flat_map(|device| &device.capabilities)
                    .find(|capability| capability.id == id)
                    .and_then(|capability| capability.value.number())
            };
            value(*left_capability_id)
                .zip(value(*right_capability_id))
                .is_some_and(|(left, right)| {
                    capability_comparison_matches(left, operator, right, *margin)
                })
        }
        AutomationCondition::RoomOccupancy { room_id, occupied } => home
            .rooms
            .iter()
            .find(|room| room.id == *room_id)
            .is_some_and(|room| {
                room.devices
                    .iter()
                    .flat_map(|device| &device.capabilities)
                    .filter(|capability| {
                        matches!(
                            capability.kind,
                            CapabilityKind::Occupancy | CapabilityKind::Presence
                        )
                    })
                    .any(|capability| capability.value.boolean().unwrap_or(false) == *occupied)
            }),
        AutomationCondition::TimeRange { start, end } => {
            let range = NaiveTime::parse_from_str(start, "%H:%M")
                .and_then(|start| NaiveTime::parse_from_str(end, "%H:%M").map(|end| (start, end)));
            range.is_ok_and(|(start, end)| {
                if start <= end {
                    now.time() >= start && now.time() <= end
                } else {
                    now.time() >= start || now.time() <= end
                }
            })
        }
        AutomationCondition::HouseholdMode { mode: expected } => *expected == mode,
        AutomationCondition::SunBelowHorizon { offset_minutes } => {
            sun_below_horizon(&household, now, *offset_minutes)
        }
    })
}

fn sun_below_horizon(
    household: &config::HouseholdConfig,
    now: chrono::DateTime<Utc>,
    offset_minutes: i32,
) -> bool {
    let (Some(latitude), Some(longitude)) = (household.latitude, household.longitude) else {
        return false;
    };
    let Some(coordinates) = Coordinates::new(latitude, longitude) else {
        return false;
    };
    let solar_day = SolarDay::new(coordinates, now.date_naive());
    let offset = Duration::minutes(i64::from(offset_minutes));
    let Some(sunrise) = solar_day.event_time(SolarEvent::Sunrise) else {
        return false;
    };
    let Some(sunset) = solar_day.event_time(SolarEvent::Sunset) else {
        return false;
    };
    let sunrise = sunrise + offset;
    let sunset = sunset + offset;
    now < sunrise || now >= sunset
}

fn capability_comparison_matches(
    left: f64,
    operator: &ComparisonOperator,
    right: f64,
    margin: f64,
) -> bool {
    if !left.is_finite() || !right.is_finite() || !margin.is_finite() || margin < 0.0 {
        return false;
    }
    match operator {
        ComparisonOperator::GreaterThan => left > right + margin,
        ComparisonOperator::LessThan => left < right - margin,
        ComparisonOperator::Equal => (left - right).abs() <= margin,
        ComparisonOperator::NotEqual => (left - right).abs() > margin,
    }
}

fn trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    capability_id: Uuid,
    previous: &CapabilityValue,
    value: &CapabilityValue,
) -> bool {
    if !enabled {
        return false;
    }
    match trigger {
        AutomationTrigger::CapabilityChanged { capability_id: id } => {
            *id == capability_id && previous != value
        }
        AutomationTrigger::NumericAbove {
            capability_id: id,
            value: threshold,
        } => {
            *id == capability_id
                && previous.number().is_some_and(|number| number <= *threshold)
                && value.number().is_some_and(|number| number > *threshold)
        }
        AutomationTrigger::NumericBelow {
            capability_id: id,
            value: threshold,
        } => {
            *id == capability_id
                && previous.number().is_some_and(|number| number >= *threshold)
                && value.number().is_some_and(|number| number < *threshold)
        }
        AutomationTrigger::BooleanBecameTrue { capability_id: id } => {
            *id == capability_id
                && previous.boolean() == Some(false)
                && value.boolean() == Some(true)
        }
        AutomationTrigger::BooleanBecameFalse { capability_id: id } => {
            *id == capability_id
                && previous.boolean() == Some(true)
                && value.boolean() == Some(false)
        }
        AutomationTrigger::EventReceived {
            capability_id: id,
            value: expected,
        } => {
            *id == capability_id
                && expected
                    .as_ref()
                    .is_none_or(|expected| value == &CapabilityValue::Text(expected.clone()))
        }
        AutomationTrigger::Time { .. } | AutomationTrigger::Manual => false,
        AutomationTrigger::HouseholdModeChanged { .. } => false,
        AutomationTrigger::CameraEvent { .. } => false,
        AutomationTrigger::MediaPlayback { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request as HttpRequest;
    use chrono::TimeZone;

    #[test]
    fn named_observations_preserve_multiple_capabilities_of_the_same_kind() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Uuid::new_v4(),
            name: "Transmission".into(),
            available: true,
            capabilities: Vec::new(),
            metadata: DeviceMetadata::default(),
        };
        let observations = [
            integrations::ObservedCapability {
                name: Some("Download rate".into()),
                kind: CapabilityKind::DataRate,
                value: CapabilityValue::Number(12_000.0),
                unit: Some("B/s".into()),
                writable: false,
                options: Vec::new(),
            },
            integrations::ObservedCapability {
                name: Some("Upload rate".into()),
                kind: CapabilityKind::DataRate,
                value: CapabilityValue::Number(800.0),
                unit: Some("B/s".into()),
                writable: false,
                options: Vec::new(),
            },
        ];

        let (added, targets) = reconcile_device_observations(&mut device, &observations);
        assert!(added);
        assert_eq!(targets.len(), 2);
        assert_eq!(device.capabilities.len(), 2);
        assert_eq!(device.capabilities[0].name, "Download rate");
        assert_eq!(device.capabilities[1].name, "Upload rate");

        let (added_again, targets_again) =
            reconcile_device_observations(&mut device, &observations);
        assert!(!added_again);
        assert_eq!(targets_again.len(), 2);
        assert_eq!(device.capabilities.len(), 2);
    }

    fn household_with_tracked_member() -> config::HouseholdConfig {
        config::HouseholdConfig {
            network_presence_grace_seconds: 300,
            members: vec![config::HouseholdMemberConfig {
                id: "luna".into(),
                name: "Luna".into(),
                network_client_ids: vec!["client:phone".into()],
            }],
            ..config::HouseholdConfig::default()
        }
    }

    fn presence_network(status: &str, clients: Vec<NetworkClient>) -> NetworkOverview {
        NetworkOverview {
            generated_at: Utc::now(),
            status: status.into(),
            devices: vec![],
            clients,
            total_poe_power_w: 0.0,
            download_bps: 0.0,
            upload_bps: 0.0,
        }
    }

    #[test]
    fn active_trusted_network_client_marks_person_home() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let network = presence_network(
            "connected",
            vec![NetworkClient {
                id: "CLIENT:PHONE".into(),
                name: "Luna's phone".into(),
                vendor: Some("Apple".into()),
                ip_address: Some("10.0.0.60".into()),
                connection: "wireless".into(),
                network: Some("Default".into()),
                connected_to: Some("Lounge AP".into()),
                connected_to_id: None,
                signal_dbm: Some(-52),
                uptime_seconds: Some(600),
                download_bps: 0.0,
                upload_bps: 0.0,
            }],
        );
        let people = evaluate_network_presence(
            &household_with_tracked_member(),
            &network,
            &mut HashMap::new(),
            now,
        );

        assert_eq!(people[0].state, PersonPresenceState::Home);
        assert_eq!(
            people[0].source.as_deref(),
            Some("Luna's phone · Lounge AP")
        );
    }

    #[test]
    fn presence_grace_absorbs_sleeping_wifi_clients_before_marking_away() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let household = household_with_tracked_member();
        let network = presence_network("connected", vec![]);
        let mut last_seen = HashMap::from([("luna".into(), now)]);

        let sleeping = evaluate_network_presence(
            &household,
            &network,
            &mut last_seen,
            now + Duration::seconds(299),
        );
        let away = evaluate_network_presence(
            &household,
            &network,
            &mut last_seen,
            now + Duration::seconds(301),
        );

        assert_eq!(sleeping[0].state, PersonPresenceState::Home);
        assert_eq!(away[0].state, PersonPresenceState::Away);
    }

    #[test]
    fn controller_outage_never_infers_that_a_person_left() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let people = evaluate_network_presence(
            &household_with_tracked_member(),
            &presence_network("error", vec![]),
            &mut HashMap::new(),
            now,
        );

        assert_eq!(people[0].state, PersonPresenceState::Unknown);
        assert_eq!(
            household_presence_evidence(&["Lounge".into()], &[]),
            "Presence is active in Lounge."
        );
    }

    #[test]
    fn context_timing_copy_comes_from_household_config() {
        let household = config::HouseholdConfig {
            away_grace_seconds: 1_200,
            quiet_hours_end: 7,
            ..config::HouseholdConfig::default()
        };

        assert_eq!(
            quiet_period_label(household.away_grace_seconds),
            "20 minutes"
        );
        assert_eq!(
            automatic_context_next_action(&HouseholdMode::Night, &household),
            "Quiet-hour routines remain active until 07:00 UTC."
        );
    }

    #[test]
    fn auth_roles_enforce_mutation_boundaries() {
        assert!(role_allows(
            &UserRole::Owner,
            &Method::DELETE,
            "/api/automations/1"
        ));
        assert!(role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/scenes/1/activate"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::DELETE,
            "/api/automations/1"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/backups/restore"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/integrations/zigbee/network"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::PUT,
            "/api/integrations/settings"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::GET,
            "/api/integrations/zigbee/backup/export"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/integrations/zigbee/backup"
        ));
        assert!(role_allows(
            &UserRole::Member,
            &Method::GET,
            "/api/devices/device/firmware"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/devices/device/firmware"
        ));
        assert!(role_allows(&UserRole::Viewer, &Method::GET, "/api/home"));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::PUT,
            "/api/cameras/camera/recording"
        ));
        assert!(!role_allows(
            &UserRole::Viewer,
            &Method::POST,
            "/api/context/mode"
        ));
    }

    #[test]
    fn login_failure_window_discards_expired_attempts() {
        let now = Utc::now();
        let mut failures = VecDeque::from([
            now - Duration::seconds(301),
            now - Duration::seconds(20),
            now - Duration::seconds(10),
        ]);
        trim_login_failures(&mut failures, now, 300);
        assert_eq!(failures.len(), 2);
    }

    #[test]
    fn device_diagnostics_surface_battery_signal_and_safety_issues() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.capabilities.extend([
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::Battery,
                name: "Battery".into(),
                writable: false,
                unit: Some("%".into()),
                value: CapabilityValue::Number(8.0),
                state_class: Some(CapabilityStateClass::Measurement),
                options: vec![],
                constraints: None,
            },
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::SignalStrength,
                name: "Signal".into(),
                writable: false,
                unit: Some("dBm".into()),
                value: CapabilityValue::Number(-82.0),
                state_class: Some(CapabilityStateClass::Measurement),
                options: vec![],
                constraints: None,
            },
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::Smoke,
                name: "Smoke".into(),
                writable: false,
                unit: None,
                value: CapabilityValue::Boolean(true),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ]);
        let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
        assert!(diagnostics.iter().any(|issue| issue.code == "low_battery"));
        assert!(diagnostics.iter().any(|issue| issue.code == "weak_signal"));
        assert!(diagnostics.iter().any(|issue| issue.code == "smoke"));
        assert!(diagnostics.iter().all(|issue| issue.code != "healthy"));
    }

    #[test]
    fn healthy_device_receives_a_quiet_positive_diagnostic() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.available = true;
        device.metadata.last_seen = Some(Utc::now());
        let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, "healthy");
        assert_eq!(diagnostics[0].severity, DeviceDiagnosticSeverity::Info);
    }

    #[test]
    fn certification_never_presents_virtual_hardware_as_verified() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.metadata.integration = Some("virtual".into());
        device.metadata.protocol = Some("virtual".into());
        let certification = build_device_certification(&device, "Lounge".into(), &[], false, false);
        assert_eq!(certification.state, DeviceCertificationState::TestOnly);
        assert!(certification.checks.iter().any(|check| {
            check.id == "identity" && check.status == CertificationCheckStatus::NotApplicable
        }));
    }

    #[test]
    fn physical_certification_requires_observed_event_history_and_automation_evidence() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.metadata.integration = Some("matter".into());
        device.metadata.protocol = Some("matter".into());
        device.metadata.manufacturer = Some("Test maker".into());
        device.metadata.model = Some("Test sensor".into());
        let event = DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id: device.id,
            event_type: "device_state_changed".into(),
            capability_id: device.capabilities.first().map(|capability| capability.id),
            capability_name: None,
            value: device
                .capabilities
                .first()
                .map(|capability| capability.value.clone()),
            source: "matter".into(),
            timestamp: Utc::now(),
        };
        let certification =
            build_device_certification(&device, "Lounge".into(), &[event], true, true);
        assert_ne!(certification.state, DeviceCertificationState::Blocked);
        assert!(certification.checks.iter().any(|check| {
            check.id == "telemetry" && check.status == CertificationCheckStatus::Passed
        }));
        assert!(certification.checks.iter().any(|check| {
            check.id == "automation" && check.status == CertificationCheckStatus::Passed
        }));
    }

    #[test]
    fn device_relationships_include_capability_rules_and_scene_actions() {
        let device = seed::seed().0.rooms[0].devices[0].clone();
        let capability_id = device.capabilities[0].id;
        let scene_id = Uuid::new_v4();
        let scene = Scene {
            id: scene_id,
            name: "Device scene".into(),
            icon: "sparkles".into(),
            actions: vec![SceneAction {
                device_id: device.id,
                capability_id,
                value: device.capabilities[0].value.clone(),
            }],
        };
        let automations = [
            Automation {
                id: Uuid::new_v4(),
                name: "Observe device".into(),
                enabled: true,
                trigger: AutomationTrigger::CapabilityChanged { capability_id },
                conditions: vec![],
                actions: vec![],
                cooldown_seconds: 30,
                policy: AutomationPolicy::default(),
                last_run: None,
            },
            Automation {
                id: Uuid::new_v4(),
                name: "Run scene".into(),
                enabled: true,
                trigger: AutomationTrigger::Manual,
                conditions: vec![],
                actions: vec![AutomationAction::ActivateScene { scene_id }],
                cooldown_seconds: 30,
                policy: AutomationPolicy::default(),
                last_run: None,
            },
        ];
        let scene_ids = related_scene_ids(&device, &[scene]);
        let automation_ids =
            related_automation_ids(&device, &automations, &scene_ids.iter().copied().collect());
        assert_eq!(scene_ids, vec![scene_id]);
        assert_eq!(automation_ids.len(), 2);
    }

    #[test]
    fn backup_validation_rejects_dangling_scene_actions() {
        let (home, mut scenes, automations) = seed::seed();
        scenes[0].actions[0].device_id = Uuid::new_v4();
        let bundle = BackupBundle {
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
            },
            history: vec![],
        };
        assert_eq!(
            validate_backup(&bundle),
            Err(StatusCode::UNPROCESSABLE_ENTITY)
        );
    }

    #[test]
    fn session_cookie_parser_ignores_unrelated_cookies() {
        let request = HttpRequest::builder()
            .header(
                header::COOKIE,
                "theme=dark; haven_session=secret-token; locale=en",
            )
            .body(Body::empty())
            .expect("valid request");
        assert_eq!(session_token(&request), Some("secret-token"));

        let unrelated = HttpRequest::builder()
            .header(header::COOKIE, "theme=dark")
            .body(Body::empty())
            .expect("valid request");
        assert_eq!(session_token(&unrelated), None);
    }

    #[test]
    fn generated_argon2_passwords_verify() {
        let salt = SaltString::encode_b64(b"a sufficiently long salt")
            .expect("valid deterministic test salt");
        let hash = Argon2::default()
            .hash_password(b"correct horse battery staple", &salt)
            .expect("hash password")
            .to_string();
        let parsed = PasswordHash::new(&hash).expect("parse password hash");
        assert!(
            Argon2::default()
                .verify_password(b"correct horse battery staple", &parsed)
                .is_ok()
        );
        assert!(
            Argon2::default()
                .verify_password(b"wrong password", &parsed)
                .is_err()
        );
    }

    #[test]
    fn context_grace_period_is_human_readable() {
        assert_eq!(quiet_period_label(10), "10 seconds");
        assert_eq!(quiet_period_label(60), "1 minute");
        assert_eq!(quiet_period_label(900), "15 minutes");
    }
    #[test]
    fn history_ranges_use_bounded_aggregation_buckets() {
        assert_eq!(history_range(Some("24h")).1, 300);
        assert_eq!(history_range(Some("7d")).1, 1_800);
        assert_eq!(history_range(Some("30d")).1, 7_200);
        assert_eq!(history_range(Some("12m")).1, 86_400);
    }

    #[test]
    fn history_downsampling_averages_each_capability_separately() {
        let id = Uuid::new_v4();
        let timestamp = chrono::DateTime::from_timestamp(1_700_000_000, 0).expect("valid time");
        let points = vec![
            HistoryPoint {
                capability_id: id,
                timestamp,
                value: 20.0,
            },
            HistoryPoint {
                capability_id: id,
                timestamp: timestamp + Duration::seconds(30),
                value: 22.0,
            },
        ];
        let result = downsample_history(&points, 300);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].value, 21.0);
    }
    #[test]
    fn native_devices_only_expire_after_the_hot_reloadable_timeout() {
        let now = Utc::now();
        assert!(!is_device_stale(now - Duration::seconds(179), now, 180));
        assert!(is_device_stale(now - Duration::seconds(181), now, 180));
    }
    fn automation(enabled: bool) -> Automation {
        let id = Uuid::new_v4();
        Automation {
            id,
            name: "Humidity fan".into(),
            enabled,
            trigger: AutomationTrigger::NumericAbove {
                capability_id: id,
                value: 70.0,
            },
            actions: vec![AutomationAction::SetCapability {
                device_id: Uuid::new_v4(),
                capability_id: Uuid::new_v4(),
                value: CapabilityValue::Boolean(true),
            }],
            conditions: vec![],
            cooldown_seconds: 300,
            policy: AutomationPolicy::default(),
            last_run: None,
        }
    }

    #[test]
    fn hysteresis_requires_a_real_reset_before_threshold_retriggers() {
        let mut automation = automation(true);
        automation.policy.hysteresis = 2.0;
        automation.policy.for_seconds = 30;
        let capability_id = match automation.trigger {
            AutomationTrigger::NumericAbove { capability_id, .. } => capability_id,
            _ => panic!("numeric trigger"),
        };
        let mut memory = AutomationTriggerMemory::default();

        assert!(
            policy_trigger_candidate(
                &automation,
                capability_id,
                &CapabilityValue::Number(69.0),
                &CapabilityValue::Number(71.0),
                &mut memory,
            )
            .is_some()
        );
        assert!(
            policy_trigger_candidate(
                &automation,
                capability_id,
                &CapabilityValue::Number(71.0),
                &CapabilityValue::Number(69.0),
                &mut memory,
            )
            .is_none()
        );
        assert!(
            policy_trigger_candidate(
                &automation,
                capability_id,
                &CapabilityValue::Number(69.0),
                &CapabilityValue::Number(71.0),
                &mut memory,
            )
            .is_none()
        );
        assert!(
            policy_trigger_candidate(
                &automation,
                capability_id,
                &CapabilityValue::Number(71.0),
                &CapabilityValue::Number(67.0),
                &mut memory,
            )
            .is_none()
        );
        assert!(
            policy_trigger_candidate(
                &automation,
                capability_id,
                &CapabilityValue::Number(67.0),
                &CapabilityValue::Number(71.0),
                &mut memory,
            )
            .is_some()
        );
    }

    #[test]
    fn durable_delay_resumes_from_its_original_deadline() {
        let past = Utc::now() - Duration::seconds(5);
        let completed =
            action_with_remaining_deadline(&AutomationAction::Delay { seconds: 30 }, Some(past));
        assert!(matches!(completed, AutomationAction::Delay { seconds: 0 }));

        let waiting = action_with_remaining_deadline(
            &AutomationAction::WaitUntil {
                condition: AutomationCondition::HouseholdMode {
                    mode: HouseholdMode::Away,
                },
                timeout_seconds: 60,
            },
            Some(Utc::now() + Duration::seconds(10)),
        );
        assert!(matches!(
            waiting,
            AutomationAction::WaitUntil {
                timeout_seconds: 9 | 10,
                ..
            }
        ));
    }
    #[test]
    fn humidity_threshold_triggers_fan() {
        let a = automation(true);
        assert!(trigger_matches(
            &a.trigger,
            a.enabled,
            a.id,
            &CapabilityValue::Number(69.0),
            &CapabilityValue::Number(71.0)
        ));
        assert!(!trigger_matches(
            &a.trigger,
            a.enabled,
            a.id,
            &CapabilityValue::Number(71.0),
            &CapabilityValue::Number(72.0)
        ));
    }
    #[test]
    fn disabled_automation_does_not_run() {
        let a = automation(false);
        assert!(!trigger_matches(
            &a.trigger,
            a.enabled,
            a.id,
            &CapabilityValue::Number(60.0),
            &CapabilityValue::Number(80.0)
        ));
    }
    #[test]
    fn boolean_edges_only_fire_on_the_requested_transition() {
        let id = Uuid::new_v4();
        let trigger = AutomationTrigger::BooleanBecameTrue { capability_id: id };
        assert!(trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Boolean(false),
            &CapabilityValue::Boolean(true)
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Boolean(true),
            &CapabilityValue::Boolean(true)
        ));
    }
    #[test]
    fn repeated_device_events_trigger_every_time() {
        let id = Uuid::new_v4();
        let trigger = AutomationTrigger::EventReceived {
            capability_id: id,
            value: Some("double_press".into()),
        };
        assert!(trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Text("double_press".into()),
            &CapabilityValue::Text("double_press".into())
        ));
        assert!(!trigger_matches(
            &trigger,
            true,
            id,
            &CapabilityValue::Text("double_press".into()),
            &CapabilityValue::Text("long_press".into())
        ));
    }

    #[test]
    fn camera_detection_trigger_matches_camera_kind_and_detection() {
        let event = CameraEvent {
            id: "event".into(),
            camera_id: Some("balcony".into()),
            camera_name: Some("Balcony camera".into()),
            kind: CameraEventKind::SmartDetection,
            detections: vec![CameraDetectionKind::Person],
            score: Some(92.0),
            started_at: Utc::now(),
            ended_at: None,
            has_thumbnail: true,
            has_clip: false,
            source_type: "smartDetectZone".into(),
        };
        let trigger = AutomationTrigger::CameraEvent {
            camera_id: Some("balcony".into()),
            kind: Some(CameraEventKind::SmartDetection),
            detection: Some(CameraDetectionKind::Person),
        };

        assert!(camera_event_trigger_matches(&trigger, true, &event));
        assert!(!camera_event_trigger_matches(&trigger, false, &event));
        assert!(!camera_event_trigger_matches(
            &AutomationTrigger::CameraEvent {
                camera_id: Some("front-door".into()),
                kind: None,
                detection: Some(CameraDetectionKind::Person),
            },
            true,
            &event,
        ));
        assert!(!camera_event_trigger_matches(
            &AutomationTrigger::CameraEvent {
                camera_id: None,
                kind: None,
                detection: Some(CameraDetectionKind::Vehicle),
            },
            true,
            &event,
        ));
    }

    #[test]
    fn media_playback_trigger_only_matches_real_state_edges() {
        let session = MediaSession {
            id: "session".into(),
            user_name: Some("Luna".into()),
            device_name: "Apple TV".into(),
            client: "Jellyfin tvOS".into(),
            state: MediaPlaybackState::Playing,
            item_id: Some("movie".into()),
            title: Some("Arrival".into()),
            series_name: None,
            season_name: None,
            media_type: Some("Movie".into()),
            position_seconds: Some(30),
            duration_seconds: Some(600),
            last_activity: Some(Utc::now()),
            supports_remote_control: true,
        };
        let trigger = AutomationTrigger::MediaPlayback {
            device_name: Some("apple tv".into()),
            state: MediaPlaybackState::Playing,
        };

        assert!(media_trigger_matches(
            &trigger,
            true,
            &session,
            &MediaPlaybackState::Stopped,
        ));
        assert!(!media_trigger_matches(
            &trigger,
            true,
            &session,
            &MediaPlaybackState::Playing,
        ));
        assert!(!media_trigger_matches(
            &trigger,
            false,
            &session,
            &MediaPlaybackState::Stopped,
        ));
    }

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

    #[test]
    fn solar_condition_tracks_real_sunset_instead_of_a_fixed_hour() {
        let household = config::HouseholdConfig {
            latitude: Some(51.5074),
            longitude: Some(-0.1278),
            ..Default::default()
        };
        let midday = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid midday");
        let night = Utc
            .with_ymd_and_hms(2026, 8, 9, 22, 0, 0)
            .single()
            .expect("valid night");
        assert!(!sun_below_horizon(&household, midday, 0));
        assert!(sun_below_horizon(&household, night, 0));
    }
    #[test]
    fn capability_comparisons_apply_a_minimum_margin() {
        assert!(capability_comparison_matches(
            19.5,
            &ComparisonOperator::LessThan,
            22.0,
            2.0
        ));
        assert!(!capability_comparison_matches(
            20.5,
            &ComparisonOperator::LessThan,
            22.0,
            2.0
        ));
        assert!(capability_comparison_matches(
            24.5,
            &ComparisonOperator::GreaterThan,
            22.0,
            2.0
        ));
    }
    #[test]
    fn capability_comparison_equality_uses_margin_as_tolerance() {
        assert!(capability_comparison_matches(
            21.8,
            &ComparisonOperator::Equal,
            22.0,
            0.25
        ));
        assert!(capability_comparison_matches(
            21.5,
            &ComparisonOperator::NotEqual,
            22.0,
            0.25
        ));
        assert!(!capability_comparison_matches(
            21.5,
            &ComparisonOperator::LessThan,
            22.0,
            f64::NAN
        ));
    }
    #[test]
    fn household_mode_triggers_only_fire_on_the_requested_transition() {
        let trigger = AutomationTrigger::HouseholdModeChanged {
            mode: HouseholdMode::Away,
        };
        assert!(household_mode_trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Home,
            &HouseholdMode::Away
        ));
        assert!(!household_mode_trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Night,
            &HouseholdMode::Home
        ));
        assert!(!household_mode_trigger_matches(
            &trigger,
            false,
            &HouseholdMode::Home,
            &HouseholdMode::Away
        ));
        assert!(!household_mode_trigger_matches(
            &trigger,
            true,
            &HouseholdMode::Away,
            &HouseholdMode::Away
        ));
    }
    #[test]
    fn seeded_away_routine_is_not_suppressed_by_a_cooldown() {
        let automation = seed::seed()
            .2
            .into_iter()
            .find(|automation| automation.name == "No one home")
            .expect("seeded away automation");
        assert_eq!(automation.cooldown_seconds, 0);
        assert!(!automation.actions.is_empty());
    }
    #[test]
    fn conditions_prevent_unrelated_execution() {
        let a = automation(true);
        assert!(!trigger_matches(
            &a.trigger,
            a.enabled,
            Uuid::new_v4(),
            &CapabilityValue::Number(60.0),
            &CapabilityValue::Number(80.0)
        ));
    }
    #[test]
    fn humidity_sensor_suggests_real_two_way_fan_automation() {
        let home = seed::seed().0;
        let humidity_device = home
            .rooms
            .iter()
            .find(|room| room.name == "Bathroom")
            .and_then(|room| {
                room.devices.iter().find(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Humidity)
                })
            })
            .expect("bathroom humidity sensor");
        let suggestions = automation_suggestions_for_device(&home, humidity_device.id);
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.key == "humidity_fan")
        );
        let automations = automation_inputs_for_device(&home, humidity_device.id, "humidity_fan")
            .expect("humidity fan rules");
        assert_eq!(automations.len(), 2);
        assert!(matches!(
            automations[0].trigger,
            AutomationTrigger::NumericAbove { value: 70.0, .. }
        ));
        assert!(matches!(
            automations[1].trigger,
            AutomationTrigger::NumericBelow { value: 60.0, .. }
        ));
    }

    #[test]
    fn irrelevant_device_does_not_receive_unsafe_automation_suggestions() {
        let home = seed::seed().0;
        let device = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.capabilities.is_empty())
            .map(|device| device.id)
            .unwrap_or_else(Uuid::new_v4);
        assert!(automation_suggestions_for_device(&home, device).is_empty());
    }

    #[test]
    fn automation_packs_install_only_when_real_capability_requirements_exist() {
        let (home, scenes, _) = seed::seed();
        let bathroom = automation_pack_inputs(&home, &scenes, "bathroom_ventilation")
            .expect("seed bathroom has humidity and fan capabilities");
        assert_eq!(bathroom.len(), 2);
        assert!(automation_pack_inputs(&home, &scenes, "away_shutdown").is_ok());
        assert!(automation_pack_inputs(&home, &scenes, "outside_air").is_ok());
        assert!(automation_pack_inputs(&home, &scenes, "leak_response").is_err());
        assert!(automation_pack_inputs(&home, &scenes, "laundry_finished").is_err());
    }
    #[test]
    fn multiple_conditions_must_all_match() {
        let home = seed::seed().0;
        let capabilities = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|device| &device.capabilities)
            .filter_map(|capability| {
                capability
                    .value
                    .number()
                    .map(|value| (capability.id, value))
            })
            .take(2)
            .collect::<Vec<_>>();
        let matching = capabilities
            .iter()
            .map(|(id, value)| AutomationCondition::Comparison {
                capability_id: *id,
                operator: ComparisonOperator::GreaterThan,
                value: CapabilityValue::Number(value - 1.0),
            })
            .collect::<Vec<_>>();
        let value_matches = |conditions: &[AutomationCondition]| {
            conditions.iter().all(|condition| match condition {
                AutomationCondition::Comparison {
                    capability_id,
                    value: CapabilityValue::Number(right),
                    ..
                } => home
                    .rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .flat_map(|device| &device.capabilities)
                    .find(|capability| capability.id == *capability_id)
                    .and_then(|capability| capability.value.number())
                    .is_some_and(|left| left > *right),
                _ => false,
            })
        };
        assert!(value_matches(&matching));
        let mut blocked = matching;
        if let AutomationCondition::Comparison { value, .. } = &mut blocked[1] {
            *value = CapabilityValue::Number(f64::MAX);
        }
        assert!(!value_matches(&blocked));
    }
    #[test]
    fn recent_run_provides_loop_protection() {
        let mut a = automation(true);
        let now = Utc::now();
        a.last_run = Some(now - Duration::seconds(10));
        assert!(automation_in_cooldown(&a, now));
        a.last_run = Some(now - Duration::seconds(301));
        assert!(!automation_in_cooldown(&a, now));
    }

    #[test]
    fn media_preset_builds_sunset_restore_and_camera_attention_routines() {
        let movie_scene = Uuid::new_v4();
        let attention_scene = Uuid::new_v4();
        let inputs = media_automation_preset_inputs(
            &MediaAutomationPresetInput {
                scene_id: movie_scene,
                attention_scene_id: Some(attention_scene),
                device_name: Some("Apple TV".into()),
                camera_id: Some("balcony-camera".into()),
            },
            Some("Apple TV".into()),
            true,
        );
        assert_eq!(inputs.len(), 3);
        assert!(matches!(
            inputs[0].conditions.as_slice(),
            [AutomationCondition::SunBelowHorizon { offset_minutes: 0 }]
        ));
        assert!(matches!(
            inputs[0].actions.as_slice(),
            [AutomationAction::ActivateSceneWithRestore { scene_id, restore_key }]
                if *scene_id == movie_scene && restore_key == "media_appletv"
        ));
        assert!(matches!(
            inputs[1].actions.as_slice(),
            [AutomationAction::RestoreScene { restore_key }]
                if restore_key == "media_appletv"
        ));
        assert!(inputs[2].actions.iter().any(|action| matches!(
            action,
            AutomationAction::ControlMedia {
                command: MediaControlAction::Pause,
                ..
            }
        )));
        assert!(inputs[2].actions.iter().any(|action| matches!(
            action,
            AutomationAction::ActivateScene { scene_id } if *scene_id == attention_scene
        )));
        assert_eq!(inputs[2].cooldown_seconds, 60);
    }
    #[test]
    fn maps_haven_commands_to_zigbee2mqtt_payload_values() {
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Switch, &CapabilityValue::Boolean(true)),
            Some(("state", serde_json::json!("ON")))
        );
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Brightness, &CapabilityValue::Number(50.0)),
            Some(("brightness", serde_json::json!(127.0)))
        );
        assert!(
            zigbee2mqtt_command(&CapabilityKind::Temperature, &CapabilityValue::Number(20.0))
                .is_none()
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(75.0)
            ),
            Some(("position", serde_json::json!(75.0)))
        );
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Lock, &CapabilityValue::Boolean(true)),
            Some(("state", serde_json::json!("LOCK")))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::FanOscillating,
                &CapabilityValue::Boolean(true)
            ),
            Some(("oscillation", serde_json::json!("ON")))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::FanPercentage,
                &CapabilityValue::Number(65.0)
            ),
            Some(("percentage", serde_json::json!(65.0)))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::TargetHumidity,
                &CapabilityValue::Number(55.0)
            ),
            Some(("target_humidity", serde_json::json!(55.0)))
        );
    }

    #[test]
    fn energy_overview_includes_generation_storage_and_load_breakdowns() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let overview = build_energy_overview(&home);
        assert!(
            overview
                .sources
                .iter()
                .any(|source| source.role == EnergyRole::Solar)
        );
        assert!(
            overview
                .sources
                .iter()
                .any(|source| source.role == EnergyRole::Battery)
        );
        assert!(!overview.devices.is_empty());
        assert!(!overview.rooms.is_empty());
        assert!(overview.home_consumption_w > 0.0);
        assert!(overview.battery_charge_percent.is_some());
        let device_total = overview
            .devices
            .iter()
            .map(|device| device.power_w)
            .sum::<f64>();
        assert!((device_total - overview.home_consumption_w).abs() < 0.01);
    }

    #[test]
    fn energy_overview_normalizes_power_units() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let grid = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.energy_role == Some(EnergyRole::Grid))
            .expect("grid meter");
        let power = grid
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("grid power");
        power.unit = Some("kW".into());
        power.value = CapabilityValue::Number(1.5);
        let overview = build_energy_overview(&home);
        assert_eq!(overview.grid_import_w, 1_500.0);
    }

    #[test]
    fn unclaimed_poe_ports_feed_energy_without_becoming_devices() {
        let home = seed::seed().0;
        let room = home.rooms[0].clone();
        let load = PoeEnergyLoad {
            id: Uuid::new_v4(),
            address: "unifi-poe:switch:1".into(),
            name: "Balcony camera".into(),
            power_w: 4.2,
            room_id: room.id,
            room_name: room.name.clone(),
        };
        let overview = build_energy_overview_with_poe(&home, &[load]);
        assert!(
            overview
                .devices
                .iter()
                .any(|device| device.name == "Balcony camera" && device.power_w == 4.2)
        );
        assert!(
            overview
                .rooms
                .iter()
                .any(|energy_room| energy_room.id == room.id && energy_room.power_w >= 4.2)
        );
    }

    #[test]
    fn claimed_unifi_power_readings_refresh_availability_heartbeat() {
        let mut home = seed::seed().0;
        let device = &mut home.rooms[0].devices[0];
        let device_id = device.id;
        let power_id = Uuid::new_v4();
        device.available = false;
        device.metadata.address = Some("unifi-poe:switch:1".into());
        device.metadata.last_seen = Utc.with_ymd_and_hms(2026, 8, 9, 10, 0, 0).single();
        device.capabilities.push(Capability {
            id: power_id,
            kind: CapabilityKind::Power,
            name: "Power".into(),
            writable: false,
            unit: Some("W".into()),
            value: CapabilityValue::Number(2.1),
            state_class: Some(CapabilityStateClass::Measurement),
            options: vec![],
            constraints: None,
        });
        let observed_at = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");

        let target = refresh_claimed_unifi_heartbeat(&mut home, "unifi-poe:switch:1", observed_at)
            .expect("claimed UniFi port");

        assert_eq!(target.0, device_id);
        assert_eq!(target.1, Some(power_id));
        assert!(
            target.2,
            "unavailable device should be reported as recovered"
        );
        let refreshed = &home.rooms[0].devices[0];
        assert!(refreshed.available);
        assert_eq!(refreshed.metadata.last_seen, Some(observed_at));
    }

    #[test]
    fn recovered_device_clears_only_its_resolved_unavailable_activity() {
        let entry = |title: &str| ActivityEntry {
            id: Uuid::new_v4(),
            kind: "system".into(),
            title: title.into(),
            reason: "No update arrived for 180 seconds.".into(),
            outcome: "Waiting for a fresh reading.".into(),
            created_at: Utc::now(),
        };
        let mut activity = VecDeque::from([
            entry("UniFi PoE · Port 1 is unavailable"),
            entry("UniFi PoE · Port 6 is unavailable"),
            entry("Movie Night activated"),
        ]);

        remove_resolved_unavailable_activity(&mut activity, "UniFi PoE · Port 1");

        assert_eq!(activity.len(), 2);
        assert!(
            activity
                .iter()
                .all(|entry| entry.title != "UniFi PoE · Port 1 is unavailable")
        );
        assert!(
            activity
                .iter()
                .any(|entry| entry.title == "UniFi PoE · Port 6 is unavailable")
        );
    }

    #[test]
    fn virtual_engine_preserves_power_reported_by_physical_integrations() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let device = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.energy_role == Some(EnergyRole::Load))
            .expect("seeded load device");
        device.metadata.integration = Some("unifi".into());
        let power = device
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("load power capability");
        power.value = CapabilityValue::Number(13.4);

        assert!(!device_is_virtual(device));
        assert_eq!(load_power_for_virtual_balance(device, 12.0), 13.4);
    }

    #[tokio::test]
    async fn unifi_client_authenticates_and_reads_poe_statistics() {
        async fn devices(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_eq!(
                headers
                    .get("x-api-key")
                    .and_then(|value| value.to_str().ok()),
                Some("test-key")
            );
            Json(serde_json::json!({"data":[{
                "mac":"AA:BB:CC:DD:EE:FF",
                "name":"Office Switch",
                "port_table":[{"port_idx":4,"name":"Office AP","poe_power":"7.25"}]
            }]}))
        }
        async fn clients(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_eq!(
                headers
                    .get("x-api-key")
                    .and_then(|value| value.to_str().ok()),
                Some("test-key")
            );
            Json(serde_json::json!({"data":[{
                "mac":"00:11:22:33:44:55",
                "hostname":"Office Mac",
                "is_wired":true
            }]}))
        }
        async fn protect(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_eq!(
                headers
                    .get("x-api-key")
                    .and_then(|value| value.to_str().ok()),
                Some("test-key")
            );
            Json(serde_json::json!({"cameras":[{
                "id":"camera-1","name":"Office Camera","marketName":"G5 Flex",
                "isConnected":true,"channels":[{"id":0,"name":"High","width":2688,"height":1512,"fps":30}]
            }]}))
        }
        let app = Router::new()
            .route("/proxy/network/api/s/default/stat/device", get(devices))
            .route("/proxy/network/api/s/default/stat/sta", get(clients))
            .route("/proxy/protect/api/bootstrap", get(protect));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("test server");
        });
        let config = config::UnifiConfig {
            enabled: true,
            base_url: format!("http://{address}"),
            api_key: "test-key".into(),
            verify_tls: true,
            ..config::UnifiConfig::default()
        };
        let snapshot = fetch_unifi_snapshot(&config).await.expect("UniFi snapshot");
        assert_eq!(snapshot.readings.len(), 1);
        assert_eq!(snapshot.readings[0].name, "Office AP");
        assert_eq!(snapshot.readings[0].power_w, 7.25);
        assert_eq!(snapshot.network.devices.len(), 1);
        assert_eq!(snapshot.network.clients[0].name, "Office Mac");
        assert_eq!(snapshot.cameras[0].name, "Office Camera");
        assert_eq!(snapshot.protect_status, "connected");
    }

    #[tokio::test]
    async fn unifi_session_cache_reuses_one_controller_login() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        async fn login(State(logins): State<Arc<AtomicUsize>>) -> StatusCode {
            logins.fetch_add(1, Ordering::SeqCst);
            StatusCode::OK
        }

        let logins = Arc::new(AtomicUsize::new(0));
        let app = Router::new()
            .route("/api/auth/login", post(login))
            .with_state(logins.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("test server");
        });
        let config = config::UnifiConfig {
            enabled: true,
            base_url: format!("http://{address}"),
            username: "haven".into(),
            password: "secret".into(),
            verify_tls: true,
            ..config::UnifiConfig::default()
        };
        let cache = Mutex::new(None);

        cached_authenticated_unifi_client(&cache, &config)
            .await
            .expect("first session");
        cached_authenticated_unifi_client(&cache, &config)
            .await
            .expect("reused session");

        assert_eq!(logins.load(Ordering::SeqCst), 1);
    }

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

    #[test]
    fn away_routine_starts_the_robot_cleaner() {
        let (home, _, automations) = seed::seed();
        let cleaner = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.name == "Robot Cleaner")
            .expect("seeded robot cleaner");
        let command = cleaner
            .capabilities
            .iter()
            .find(|capability| capability.kind == CapabilityKind::VacuumCommand)
            .expect("vacuum command capability");
        let away = automations
            .iter()
            .find(|automation| automation.name == "No one home")
            .expect("away automation");

        assert!(away.actions.iter().any(|action| matches!(
            action,
            AutomationAction::SetCapability { device_id, capability_id, value }
                if *device_id == cleaner.id
                    && *capability_id == command.id
                    && value == &CapabilityValue::Text("start".into())
        )));
    }

    #[test]
    fn standard_gatt_environmental_values_decode_to_core_capabilities() {
        let device = config::BluetoothGattDeviceConfig::default();
        let uuid = Uuid::parse_str("00002a6e-0000-1000-8000-00805f9b34fb")
            .expect("standard temperature UUID");
        let codec = bluetooth_gatt_codec(uuid, &device).expect("standard codec");
        let observation = decode_bluetooth_gatt_value(&2_215_i16.to_le_bytes(), &codec)
            .expect("temperature value");
        assert_eq!(observation.kind, CapabilityKind::Temperature);
        assert!(
            observation
                .value
                .number()
                .is_some_and(|value| (value - 22.15).abs() < 1e-9)
        );
        assert_eq!(observation.unit.as_deref(), Some("°C"));
    }

    #[test]
    fn custom_gatt_codec_round_trips_writable_numbers() {
        let codec = config::BluetoothGattCharacteristicConfig {
            uuid: "00000000-0000-0000-0000-000000000001".into(),
            kind: CapabilityKind::Brightness,
            format: config::BluetoothGattValueFormat::Uint16Le,
            scale: 0.1,
            offset: -10.0,
            unit: "%".into(),
            writable: true,
        };
        let bytes = encode_bluetooth_gatt_value(&CapabilityValue::Number(42.0), &codec)
            .expect("encoded GATT value");
        let decoded = decode_bluetooth_gatt_value(&bytes, &codec).expect("decoded GATT value");
        assert_eq!(decoded.value, CapabilityValue::Number(42.0));
        assert!(decoded.writable);
    }

    #[test]
    fn notification_routes_respect_quiet_hours_but_never_silence_critical_alerts() {
        let delivery = config::BrrrConfig::default();
        let household = config::HouseholdConfig {
            quiet_hours_start: 22,
            quiet_hours_end: 7,
            ..config::HouseholdConfig::default()
        };
        assert_eq!(
            notification_interruption_level("Laundry finished", &delivery, &household, 23),
            "passive"
        );
        assert_eq!(
            notification_interruption_level(
                "Smoke detected in the kitchen",
                &delivery,
                &household,
                23,
            ),
            "critical"
        );
        assert_eq!(
            notification_interruption_level(
                "Front door has been open for ten minutes",
                &delivery,
                &household,
                23,
            ),
            "time-sensitive"
        );
    }

    #[test]
    fn notification_settings_report_secret_presence_without_returning_the_key() {
        let mut config = Config::default();
        config.notifications.brrr.enabled = true;
        config.notifications.brrr.webhook_key = "br_private_key_material".into();
        let settings = notification_delivery_snapshot(&config, true);
        assert!(settings.enabled);
        assert!(settings.webhook_configured);
        assert!(
            !serde_json::to_string(&settings)
                .expect("serialize settings")
                .contains("private_key_material")
        );
    }

    #[test]
    fn webhook_secret_comparison_uses_full_digest() {
        assert!(constant_time_secret_eq(
            "sixteen-byte-secret",
            "sixteen-byte-secret"
        ));
        assert!(!constant_time_secret_eq(
            "sixteen-byte-secret",
            "sixteen-byte-secreu"
        ));
        assert!(!constant_time_secret_eq("short", "sixteen-byte-secret"));
    }
}
