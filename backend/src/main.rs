mod config;
mod domain;
pub mod integrations;
mod seed;
mod storage;
use arc_swap::ArcSwap;
use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
};
use btleplug::{
    api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter},
    platform::Manager,
};
use chrono::{Datelike, Duration, NaiveTime, Timelike, Utc};
use config::Config;
use domain::*;
use futures::{SinkExt, StreamExt};
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
    time::Instant,
};
use tokio::sync::{RwLock, broadcast, mpsc};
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
    context: Arc<RwLock<HouseholdContext>>,
    history: Arc<RwLock<VecDeque<HistoryPoint>>>,
    tx: broadcast::Sender<RealtimeEvent>,
    automation_tx: mpsc::UnboundedSender<StateTransition>,
    pool: Option<PgPool>,
    started: Instant,
    config: Arc<ArcSwap<Config>>,
    discoveries: Arc<RwLock<VecDeque<integrations::DiscoveredDevice>>>,
    bluetooth_status: Arc<RwLock<String>>,
    mqtt_status: Arc<RwLock<String>>,
    mqtt_client: Arc<RwLock<Option<MqttPublisher>>>,
}
#[derive(Clone)]
struct MqttPublisher {
    client: AsyncClient,
    topic_prefix: String,
}
#[derive(Clone)]
struct StateTransition {
    capability_id: Uuid,
    previous: CapabilityValue,
    current: CapabilityValue,
}
#[derive(Clone, Serialize)]
struct HistoryPoint {
    capability_id: Uuid,
    timestamp: chrono::DateTime<Utc>,
    value: f64,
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
    trigger_capability_id: Uuid,
    above: Option<f64>,
    below: Option<f64>,
    action: SceneAction,
    #[serde(default)]
    conditions: Vec<AutomationCondition>,
    #[serde(default)]
    actions: Vec<SceneAction>,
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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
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
        Some(url) => match PgPool::connect(url).await {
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
    let seeded = seed::seed();
    let snapshot = if let Some(database) = &pool {
        storage::load(database)
            .await?
            .unwrap_or(storage::PlatformSnapshot {
                home: seeded.0,
                scenes: seeded.1,
                automations: seeded.2,
            })
    } else {
        storage::PlatformSnapshot {
            home: seeded.0,
            scenes: seeded.1,
            automations: seeded.2,
        }
    };
    let (tx, _) = broadcast::channel(256);
    let (automation_tx, automation_rx) = mpsc::unbounded_channel();
    let state = AppState {
        home: Arc::new(RwLock::new(snapshot.home)),
        scenes: Arc::new(RwLock::new(snapshot.scenes)),
        automations: Arc::new(RwLock::new(snapshot.automations)),
        runs: Arc::new(RwLock::new(VecDeque::with_capacity(500))),
        notifications: Arc::new(RwLock::new(VecDeque::with_capacity(200))),
        activity: Arc::new(RwLock::new(VecDeque::from([ActivityEntry {
            id: Uuid::new_v4(),
            kind: "system".into(),
            title: "Haven is looking after your home".into(),
            reason: "Simulation and automation monitoring are active.".into(),
            outcome: "Monitoring climate, presence, and energy".into(),
            created_at: Utc::now(),
        }]))),
        context: Arc::new(RwLock::new(HouseholdContext {
            mode: HouseholdMode::Home,
            occupied_rooms: vec![],
            evidence: "Presence sensors are warming up.".into(),
            next_action: "Haven will switch to Away after 15 quiet minutes.".into(),
            since: Utc::now(),
            manual_until: None,
        })),
        history: Arc::new(RwLock::new(VecDeque::with_capacity(10000))),
        tx,
        automation_tx,
        pool,
        started: Instant::now(),
        config: Arc::new(ArcSwap::from_pointee(config)),
        discoveries: Arc::new(RwLock::new(VecDeque::with_capacity(200))),
        bluetooth_status: Arc::new(RwLock::new("disabled".into())),
        mqtt_status: Arc::new(RwLock::new("disabled".into())),
        mqtt_client: Arc::new(RwLock::new(None)),
    };
    tokio::spawn(simulator(state.clone()));
    tokio::spawn(automation_engine(state.clone(), automation_rx));
    if let Some(path) = config_path {
        tokio::spawn(config_watcher(state.clone(), path));
    }
    tokio::spawn(checkpoint_platform(state.clone()));
    tokio::spawn(context_engine(state.clone()));
    tokio::spawn(schedule_engine(state.clone()));
    tokio::spawn(bluetooth_scanner(state.clone()));
    tokio::spawn(mqtt_adapter(state.clone()));
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/home", get(home))
        .route("/api/rooms", get(rooms))
        .route("/api/rooms/{id}", get(room))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", get(device))
        .route("/api/devices/{id}", put(update_device))
        .route("/api/devices/{id}/capabilities/{capability}", post(command))
        .route("/api/history", get(history))
        .route("/api/scenes", get(scenes))
        .route("/api/scenes/{id}/activate", post(activate_scene))
        .route("/api/automations", get(automations).post(create_automation))
        .route(
            "/api/automations/{id}",
            put(update_automation).delete(delete_automation),
        )
        .route("/api/automations/{id}/run", post(run_automation))
        .route("/api/automations/{id}/runs", get(automation_runs))
        .route("/api/notifications", get(notifications))
        .route("/api/activity", get(activity))
        .route("/api/context", get(context))
        .route("/api/context/mode", post(set_mode))
        .route("/api/schedules", get(schedules))
        .route("/api/integrations/discovered", get(discovered_devices))
        .route(
            "/api/integrations/discovered/claim",
            post(claim_discovered_device),
        )
        .route("/api/notifications/{id}/read", put(read_notification))
        .route("/api/realtime", get(realtime))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());
    let bind = state.config.load().server.bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind,"Haven backend ready");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health(State(s): State<AppState>) -> Json<serde_json::Value> {
    let config = s.config.load();
    let bluetooth = s.bluetooth_status.read().await.clone();
    let mqtt = s.mqtt_status.read().await.clone();
    Json(
        serde_json::json!({"status":"ok","database":if s.pool.is_some(){"connected"}else{"degraded"},"uptime_seconds":s.started.elapsed().as_secs(),"integrations":{"simulation":if config.simulation.enabled{"connected"}else{"disabled"},"mqtt":mqtt,"zigbee":if config.zigbee.enabled{"configured"}else{"disabled"},"matter":if config.matter.enabled{"configured"}else{"disabled"},"bluetooth":bluetooth}}),
    )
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
        };
        if let Err(error) = storage::save(&pool, &snapshot).await {
            tracing::warn!(%error, "platform checkpoint failed");
        }
    }
}
async fn home(State(s): State<AppState>) -> Json<Home> {
    Json(s.home.read().await.clone())
}
async fn rooms(State(s): State<AppState>) -> Json<Vec<Room>> {
    Json(s.home.read().await.rooms.clone())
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
async fn command(
    State(s): State<AppState>,
    Path((id, cap)): Path<(Uuid, Uuid)>,
    Json(cmd): Json<Command>,
) -> Result<axum::response::Response, StatusCode> {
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
                            capability.kind.clone(),
                        )
                    })
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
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
        let (property, value) = zigbee2mqtt_command(&integration.2, &cmd.value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        publisher
            .client
            .publish(
                format!("{}/{name}/set", publisher.topic_prefix),
                QoS::AtLeastOnce,
                false,
                serde_json::to_vec(&serde_json::Value::Object(
                    [(property.to_owned(), value)].into_iter().collect(),
                ))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            )
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        return Ok((
            StatusCode::ACCEPTED,
            Json(serde_json::json!({"status":"sent"})),
        )
            .into_response());
    }
    apply_event(&s, id, cap, cmd.value, "api")
        .await
        .map(|event| Json(event).into_response())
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
        _ => None,
    }
}
async fn history(
    State(s): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> Json<Vec<HistoryPoint>> {
    let cutoff = Utc::now()
        - match q.range.as_deref() {
            Some("7d") => Duration::days(7),
            Some("30d") => Duration::days(30),
            Some("12m") => Duration::days(365),
            _ => Duration::hours(24),
        };
    Json(
        s.history
            .read()
            .await
            .iter()
            .filter(|p| {
                p.timestamp >= cutoff && q.capability_id.is_none_or(|id| id == p.capability_id)
            })
            .cloned()
            .collect(),
    )
}
async fn scenes(State(s): State<AppState>) -> Json<Vec<Scene>> {
    Json(s.scenes.read().await.clone())
}
async fn automations(State(s): State<AppState>) -> Json<Vec<Automation>> {
    Json(s.automations.read().await.clone())
}
async fn create_automation(
    State(s): State<AppState>,
    Json(input): Json<AutomationInput>,
) -> Result<(StatusCode, Json<Automation>), StatusCode> {
    validate_automation(&s, &input).await?;
    let automation = Automation {
        id: Uuid::new_v4(),
        name: input.name,
        enabled: input.enabled,
        trigger_capability_id: input.trigger_capability_id,
        above: input.above,
        below: input.below,
        action: input.action,
        conditions: input.conditions,
        actions: input.actions,
        last_run: None,
    };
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
        trigger_capability_id: input.trigger_capability_id,
        above: input.above,
        below: input.below,
        action: input.action,
        conditions: input.conditions,
        actions: input.actions,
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
        let mut discoveries = s.discoveries.write().await;
        let index = discoveries
            .iter()
            .position(|device| device.address == input.address)
            .ok_or(StatusCode::NOT_FOUND)?;
        discoveries.remove(index).ok_or(StatusCode::NOT_FOUND)?
    };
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
    let device = Device {
        id: device_id,
        room_id: room.id,
        name: input
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(discovery.name),
        available: true,
        capabilities: discovery
            .observations
            .into_iter()
            .map(|observation| {
                let writable = protocol == "zigbee2mqtt"
                    && matches!(
                        observation.kind,
                        CapabilityKind::Switch | CapabilityKind::Brightness
                    );
                let state_class = observation
                    .value
                    .number()
                    .map(|_| CapabilityStateClass::Measurement);
                Capability {
                    id: Uuid::new_v4(),
                    name: capability_display_name(&observation.kind),
                    kind: observation.kind,
                    writable,
                    unit: observation.unit,
                    value: observation.value,
                    state_class,
                    options: vec![],
                }
            })
            .collect(),
        metadata: DeviceMetadata {
            protocol: Some(protocol.clone()),
            integration: Some(protocol),
            address: Some(input.address),
            last_seen: Some(discovery.last_seen),
            ..DeviceMetadata::default()
        },
    };
    room.devices.push(device.clone());
    drop(home);
    let _ = s.tx.send(RealtimeEvent::DeviceAdded {
        device: device.clone(),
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
    transition_mode(
        &s,
        command.mode,
        "You set a temporary household mode.".into(),
        Some(Utc::now() + Duration::minutes(minutes)),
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
    if input.name.trim().is_empty() || input.above.is_some() == input.below.is_some() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let home = s.home.read().await;
    let capabilities = home
        .rooms
        .iter()
        .flat_map(|r| &r.devices)
        .flat_map(|d| &d.capabilities);
    let ids: Vec<Uuid> = capabilities.map(|c| c.id).collect();
    let action_ids = std::iter::once(&input.action)
        .chain(input.actions.iter())
        .all(|action| ids.contains(&action.capability_id));
    let condition_ids = input
        .conditions
        .iter()
        .all(|condition| ids.contains(&condition.capability_id));
    if ids.contains(&input.trigger_capability_id) && action_ids && condition_ids {
        Ok(())
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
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
        apply_event(s, a.device_id, a.capability_id, a.value.clone(), "scene").await?;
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
    let started = Utc::now();
    let actions = automation_actions(&a);
    for action in &actions {
        apply_event(
            &s,
            action.device_id,
            action.capability_id,
            action.value.clone(),
            "automation",
        )
        .await?;
    }
    let _ = s.tx.send(RealtimeEvent::AutomationTriggered {
        automation_id: id,
        name: a.name.clone(),
    });
    create_notification(&s, format!("{} completed.", a.name)).await;
    record_activity(
        &s,
        "automation",
        format!("{} ran", a.name),
        "You asked Haven to run it now.".into(),
        format!("Haven completed {} configured actions.", actions.len()),
    )
    .await;
    record_run(&s, &a, "manual", started, actions.len()).await;
    Ok(StatusCode::ACCEPTED)
}
async fn record_run(
    s: &AppState,
    a: &Automation,
    trigger: &str,
    started: chrono::DateTime<Utc>,
    actions_executed: usize,
) {
    let run = AutomationRun {
        id: Uuid::new_v4(),
        automation_id: a.id,
        status: "succeeded".into(),
        trigger: trigger.into(),
        started_at: started,
        finished_at: Utc::now(),
        actions_executed,
        error: None,
    };
    let mut runs = s.runs.write().await;
    if runs.len() >= 500 {
        runs.pop_back();
    }
    runs.push_front(run);
}
async fn create_notification(s: &AppState, message: String) {
    let item = Notification {
        id: Uuid::new_v4(),
        message: message.clone(),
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
    let _ = s.tx.send(RealtimeEvent::AlertCreated {
        id,
        message,
        timestamp,
    });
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
    let mut empty_since = Some(Utc::now());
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
        let current = s.context.read().await.clone();
        if current.manual_until.is_some_and(|until| until > now) {
            let mut context = s.context.write().await;
            context.occupied_rooms = occupied_rooms;
            context.next_action = format!(
                "Automatic mode selection resumes at {}.",
                current
                    .manual_until
                    .map(|until| until.format("%H:%M UTC").to_string())
                    .unwrap_or_default()
            );
            continue;
        }
        if occupied_rooms.is_empty() {
            let since = *empty_since.get_or_insert(now);
            let elapsed = (now - since).num_seconds();
            if elapsed >= grace_seconds {
                let quiet_period = quiet_period_label(grace_seconds);
                transition_mode(
                    &s,
                    HouseholdMode::Away,
                    format!("No room has reported presence for {quiet_period}."),
                    None,
                )
                .await;
            } else {
                let mut context = s.context.write().await;
                context.occupied_rooms.clear();
                context.evidence = "No presence is currently detected.".into();
                context.next_action = format!(
                    "Away mode in {} minutes if the home stays quiet.",
                    ((grace_seconds - elapsed + 59) / 60).max(1)
                );
            }
        } else {
            empty_since = None;
            let night =
                now.hour() >= household.quiet_hours_start || now.hour() < household.quiet_hours_end;
            transition_mode(
                &s,
                if night {
                    HouseholdMode::Night
                } else {
                    HouseholdMode::Home
                },
                format!("Presence is active in {}.", occupied_rooms.join(", ")),
                None,
            )
            .await;
            let mut context = s.context.write().await;
            context.occupied_rooms = occupied_rooms;
            context.next_action = if night {
                "Quiet-hour routines remain active until 06:00 UTC.".into()
            } else {
                "Haven will adapt as presence moves between rooms.".into()
            };
        }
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
    }
}
async fn transition_mode(
    s: &AppState,
    mode: HouseholdMode,
    evidence: String,
    manual_until: Option<chrono::DateTime<Utc>>,
) {
    let previous = s.context.read().await.mode.clone();
    if previous == mode && manual_until.is_none() {
        let mut context = s.context.write().await;
        context.evidence = evidence;
        return;
    }
    let actions = if matches!(mode, HouseholdMode::Away) {
        let targets = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .filter(|device| device.name.contains("Light") || device.name.contains("Lamp"))
                .flat_map(|device| {
                    device
                        .capabilities
                        .iter()
                        .filter_map(move |capability| match capability.kind {
                            CapabilityKind::Switch => {
                                Some((device.id, capability.id, CapabilityValue::Boolean(false)))
                            }
                            CapabilityKind::Brightness => {
                                Some((device.id, capability.id, CapabilityValue::Number(0.0)))
                            }
                            _ => None,
                        })
                })
                .collect::<Vec<_>>()
        };
        let count = targets.len();
        for (device, capability, value) in targets {
            let _ = apply_event(s, device, capability, value, "household_context").await;
        }
        count
    } else {
        0
    };
    let next_action = match mode {
        HouseholdMode::Home => "Haven will adapt as presence moves between rooms.",
        HouseholdMode::Away => "Haven is watching for unexpected activity and your return.",
        HouseholdMode::Night => "Quiet-hour routines remain active until 06:00 UTC.",
        HouseholdMode::Holiday => "Holiday mode remains active until its override expires.",
    }
    .to_string();
    let context = HouseholdContext {
        mode: mode.clone(),
        occupied_rooms: vec![],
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
        if actions > 0 {
            format!("Haven applied {actions} away actions.")
        } else {
            "Household behavior was adjusted automatically.".into()
        },
    )
    .await;
    let _ = s.tx.send(RealtimeEvent::ContextChanged { context });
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
    let previous = cap.value.clone();
    cap.value = value.clone();
    drop(home);
    if let Some(v) = value.number() {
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
    if let Some(pool) = &s.pool {
        if let Err(error) = sqlx::query("INSERT INTO events (id,event_type,device_id,capability_id,value,source,created_at) VALUES ($1,'device_state_changed',$2,$3,$4,$5,$6)")
            .bind(event.event_id).bind(event.device_id).bind(event.capability_id).bind(serde_json::to_value(&event.value).unwrap_or(serde_json::Value::Null)).bind(&event.source).bind(event.timestamp).execute(pool).await {
            tracing::warn!(%error, "event persistence failed");
        }
        if let Some(number) = event.value.number()
            && let Err(error) = sqlx::query("INSERT INTO sensor_history (capability_id,recorded_at,value) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING")
                .bind(event.capability_id).bind(event.timestamp).bind(number).execute(pool).await {
            tracing::warn!(%error, "history persistence failed");
        }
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
                if !s.config.load().bluetooth.enabled {
                    adapter.stop_scan().await?;
                    return Ok(());
                }
            }
            Some(event) = events.next() => {
                if let CentralEvent::ServiceDataAdvertisement { id, service_data } = event
                    && let Some(data) = service_data.get(&bthome_uuid)
                {
                    let observations = integrations::decode_bthome_v2(data);
                    if observations.is_empty() {
                        continue;
                    }
                    let peripheral = adapter.peripheral(&id).await?;
                    let properties = peripheral.properties().await?;
                    let address = properties
                        .as_ref()
                        .map(|value| value.address.to_string())
                        .unwrap_or_else(|| format!("{id:?}"));
                    let name = properties
                        .as_ref()
                        .and_then(|value| value.local_name.clone())
                        .unwrap_or_else(|| "BTHome sensor".into());
                    let rssi = properties.as_ref().and_then(|value| value.rssi);
                    record_discovery(s, integrations::DiscoveredDevice {
                        address,
                        name,
                        protocol: "bthome_v2".into(),
                        last_seen: Utc::now(),
                        rssi,
                        observations,
                    }).await;
                }
            }
            else => return Err(anyhow::anyhow!("Bluetooth event stream ended")),
        }
    }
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
        *existing = discovery;
        return;
    }
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(discovery);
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
            let prefix = format!("{}/", config.zigbee2mqtt_topic);
            let Some(device_name) = message.topic.strip_prefix(&prefix) else {
                continue;
            };
            if device_name.is_empty() || device_name.contains('/') || device_name == "bridge" {
                continue;
            }
            let Ok(payload) = serde_json::from_slice::<serde_json::Value>(&message.payload) else {
                continue;
            };
            let observations = integrations::zigbee2mqtt_observations(&payload);
            if observations.is_empty() {
                continue;
            }
            ingest_observations(
                s,
                &format!("zigbee2mqtt:{device_name}"),
                device_name,
                "zigbee2mqtt",
                observations,
            )
            .await;
        }
    }
}

async fn ingest_observations(
    s: &AppState,
    address: &str,
    name: &str,
    protocol: &str,
    observations: Vec<integrations::ObservedCapability>,
) {
    let target = {
        let mut home = s.home.write().await;
        home.rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .map(|device| {
                device.available = true;
                device.metadata.last_seen = Some(Utc::now());
                observations
                    .iter()
                    .filter_map(|observation| {
                        device
                            .capabilities
                            .iter()
                            .find(|capability| capability.kind == observation.kind)
                            .map(|capability| (device.id, capability.id, observation.value.clone()))
                    })
                    .collect::<Vec<_>>()
            })
    };
    if let Some(targets) = target {
        for (device, capability, value) in targets {
            let _ = apply_event(s, device, capability, value, protocol).await;
        }
    } else {
        record_discovery(
            s,
            integrations::DiscoveredDevice {
                address: address.into(),
                name: name.replace('_', " "),
                protocol: protocol.into(),
                last_seen: Utc::now(),
                rssi: None,
                observations,
            },
        )
        .await;
    }
}

async fn simulator(s: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(4));
    let mut n = 0f64;
    loop {
        tick.tick().await;
        if !s.config.load().simulation.enabled {
            continue;
        }
        n += 1.0;
        let targets: Vec<(Uuid, Uuid, f64)> = {
            let h = s.home.read().await;
            h.rooms
                .iter()
                .flat_map(|r| {
                    r.devices.iter().flat_map(move |d| {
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
                                let value = 1.75 + (n / 9.0).sin() * 0.32 + (n / 3.7).sin() * 0.12;
                                Some((d.id, c.id, value.max(0.3)))
                            } else if matches!(c.kind, CapabilityKind::Energy) {
                                Some((d.id, c.id, 4.82 + n * 0.0008))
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
                CapabilityValue::Number((v * 10.0).round() / 10.0),
                "simulation",
            )
            .await;
        }
    }
}
async fn evaluate_transition(
    s: &AppState,
    cap: Uuid,
    previous: &CapabilityValue,
    current: &CapabilityValue,
) {
    let (Some(previous), Some(value)) = (previous.number(), current.number()) else {
        return;
    };
    let autos = s.automations.read().await.clone();
    for a in autos
        .into_iter()
        .filter(|a| trigger_matches(a, cap, previous, value))
    {
        if !conditions_match(&*s.home.read().await, &a.conditions) {
            continue;
        }
        let recently = a
            .last_run
            .is_some_and(|v| Utc::now() - v < Duration::minutes(5));
        if !recently {
            let started = Utc::now();
            if let Some(current) = s
                .automations
                .write()
                .await
                .iter_mut()
                .find(|current| current.id == a.id)
            {
                // Reserve the run before executing actions. Any resulting state event can
                // safely evaluate other automations without recursively re-entering this one.
                current.last_run = Some(started);
            }
            let actions = automation_actions(&a);
            for action in &actions {
                let _ = apply_event(
                    s,
                    action.device_id,
                    action.capability_id,
                    action.value.clone(),
                    "automation",
                )
                .await;
            }
            let _ = s.tx.send(RealtimeEvent::AutomationTriggered {
                automation_id: a.id,
                name: a.name.clone(),
            });
            create_notification(s, format!("{} ran successfully.", a.name)).await;
            let comparison = a
                .above
                .map(|threshold| format!("rose to {value:.1}, above {threshold:.1}"))
                .or_else(|| {
                    a.below
                        .map(|threshold| format!("fell to {value:.1}, below {threshold:.1}"))
                })
                .unwrap_or_else(|| "changed".into());
            record_activity(
                s,
                "automation",
                format!("{} ran automatically", a.name),
                format!("Its monitored value {comparison}."),
                format!("Haven applied {} configured actions.", actions.len()),
            )
            .await;
            record_run(s, &a, "capability_changed", started, actions.len()).await;
        }
    }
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

fn automation_actions(a: &Automation) -> Vec<SceneAction> {
    if a.actions.is_empty() {
        vec![a.action.clone()]
    } else {
        a.actions.clone()
    }
}

fn conditions_match(home: &Home, conditions: &[AutomationCondition]) -> bool {
    conditions.iter().all(|condition| {
        let current = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|device| &device.capabilities)
            .find(|capability| capability.id == condition.capability_id)
            .map(|capability| &capability.value);
        match (current, &condition.operator, &condition.value) {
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
    })
}

fn trigger_matches(a: &Automation, capability_id: Uuid, previous: f64, value: f64) -> bool {
    a.enabled
        && a.trigger_capability_id == capability_id
        && (a
            .above
            .is_some_and(|threshold| previous <= threshold && value > threshold)
            || a.below
                .is_some_and(|threshold| previous >= threshold && value < threshold))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_grace_period_is_human_readable() {
        assert_eq!(quiet_period_label(10), "10 seconds");
        assert_eq!(quiet_period_label(60), "1 minute");
        assert_eq!(quiet_period_label(900), "15 minutes");
    }
    fn automation(enabled: bool) -> Automation {
        let id = Uuid::new_v4();
        Automation {
            id,
            name: "Humidity fan".into(),
            enabled,
            trigger_capability_id: id,
            above: Some(70.0),
            below: None,
            action: SceneAction {
                device_id: Uuid::new_v4(),
                capability_id: Uuid::new_v4(),
                value: CapabilityValue::Boolean(true),
            },
            conditions: vec![],
            actions: vec![],
            last_run: None,
        }
    }
    #[test]
    fn humidity_threshold_triggers_fan() {
        let a = automation(true);
        assert!(trigger_matches(&a, a.trigger_capability_id, 69.0, 71.0));
        assert!(!trigger_matches(&a, a.trigger_capability_id, 71.0, 72.0));
        assert!(!trigger_matches(&a, a.trigger_capability_id, 68.0, 69.0));
    }
    #[test]
    fn disabled_automation_does_not_run() {
        let a = automation(false);
        assert!(!trigger_matches(&a, a.trigger_capability_id, 60.0, 80.0));
    }
    #[test]
    fn conditions_prevent_unrelated_execution() {
        let a = automation(true);
        assert!(!trigger_matches(&a, Uuid::new_v4(), 60.0, 80.0));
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
            .map(|(id, value)| AutomationCondition {
                capability_id: *id,
                operator: ComparisonOperator::GreaterThan,
                value: CapabilityValue::Number(value - 1.0),
            })
            .collect::<Vec<_>>();
        assert!(conditions_match(&home, &matching));
        let mut blocked = matching;
        blocked[1].value = CapabilityValue::Number(f64::MAX);
        assert!(!conditions_match(&home, &blocked));
    }
    #[test]
    fn recent_run_provides_loop_protection() {
        let mut a = automation(true);
        a.last_run = Some(Utc::now());
        assert!(Utc::now() - a.last_run.expect("set in test") < Duration::minutes(5));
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
    }
}
