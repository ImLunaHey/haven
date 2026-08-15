use crate::{
    RailOverview, SunOverview, TflOverview, apple_tv,
    automation_transition_runtime::StateTransition,
    automation_trigger_policy::AutomationTriggerMemory, bootstrap::Bootstrap, config, domain::*,
    energy::PoeEnergyLoad, history::HistoryPoint, homekit, integrations, matter,
    onvif_state::OnvifState, sonos_state::SonosState, state_engine::ControllerCommand, storage,
    thread, upnp_state::UpnpState, zigbee, zwave,
};
use arc_swap::ArcSwap;
use btleplug::{api::Characteristic, platform::Peripheral};
use chrono::{DateTime, Utc};
use lucid_auth::AuthService;
use rumqttc::AsyncClient;
use sqlx::PgPool;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};
use tokio::sync::{Mutex, RwLock, broadcast, mpsc};
use uuid::Uuid;

pub(crate) struct AppServices {
    pub(crate) realtime: broadcast::Sender<RealtimeEvent>,
    pub(crate) automation: mpsc::UnboundedSender<StateTransition>,
    pub(crate) controller: mpsc::UnboundedSender<ControllerCommand>,
    pub(crate) adapter: broadcast::Sender<integrations::AdapterCommand>,
    pub(crate) zigbee: zigbee::ZigbeeService,
    pub(crate) matter: matter::MatterService,
    pub(crate) thread: thread::ThreadService,
    pub(crate) apple_tv: apple_tv::AppleTvService,
    pub(crate) homekit: homekit::HomeKitService,
    pub(crate) zwave: zwave::ZWaveService,
}

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) home: Arc<RwLock<Home>>,
    pub(crate) scenes: Arc<RwLock<Vec<Scene>>>,
    pub(crate) automations: Arc<RwLock<Vec<Automation>>>,
    pub(crate) runs: Arc<RwLock<VecDeque<AutomationRun>>>,
    pub(crate) notifications: Arc<RwLock<VecDeque<Notification>>>,
    pub(crate) activity: Arc<RwLock<VecDeque<ActivityEntry>>>,
    pub(crate) calendar: Arc<RwLock<Vec<CalendarEvent>>>,
    pub(crate) todos: Arc<RwLock<Vec<TodoItem>>>,
    pub(crate) context: Arc<RwLock<HouseholdContext>>,
    pub(crate) history: Arc<RwLock<VecDeque<HistoryPoint>>>,
    pub(crate) device_events: Arc<RwLock<VecDeque<DeviceTimelineEvent>>>,
    pub(crate) certifications: Arc<RwLock<VecDeque<DeviceCertification>>>,
    pub(crate) cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) generic_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) reolink_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) ring_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) nest_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) netatmo_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) august_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) yale_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) camera_events: Arc<RwLock<VecDeque<CameraEvent>>>,
    pub(crate) protect_events_initialized: Arc<AtomicBool>,
    pub(crate) poe_loads: Arc<RwLock<Vec<PoeEnergyLoad>>>,
    pub(crate) tx: broadcast::Sender<RealtimeEvent>,
    pub(crate) automation_tx: mpsc::UnboundedSender<StateTransition>,
    pub(crate) controller_tx: mpsc::UnboundedSender<ControllerCommand>,
    pub(crate) adapter_tx: broadcast::Sender<integrations::AdapterCommand>,
    pub(crate) pool: Option<PgPool>,
    pub(crate) auth: Arc<AuthService>,
    pub(crate) started_at: DateTime<Utc>,
    pub(crate) previous_checkpoint_at: Option<DateTime<Utc>>,
    pub(crate) config: Arc<ArcSwap<config::Config>>,
    pub(crate) config_path: Option<Arc<PathBuf>>,
    pub(crate) config_write_lock: Arc<Mutex<()>>,
    pub(crate) nest_oauth_states: Arc<Mutex<HashMap<String, Instant>>>,
    pub(crate) netatmo_oauth_states: Arc<Mutex<HashMap<String, Instant>>>,
    pub(crate) yalexs_oauth_states: Arc<Mutex<HashMap<String, (Instant, String)>>>,
    pub(crate) discoveries: Arc<RwLock<VecDeque<integrations::DiscoveredDevice>>>,
    integration: IntegrationRuntimeState,
    pub(crate) media: Arc<RwLock<MediaOverview>>,
    pub(crate) media_library: Arc<RwLock<Vec<MediaItem>>>,
    pub(crate) jellyfin_initialized: Arc<AtomicBool>,
    pub(crate) scene_restore_points: Arc<RwLock<HashMap<String, Vec<SceneAction>>>>,
    pub(crate) unifi_session: Arc<Mutex<Option<crate::unifi_client::UnifiSession>>>,
    pub(crate) network: Arc<RwLock<NetworkOverview>>,
    pub(crate) mqtt_client: Arc<RwLock<Option<MqttPublisher>>>,
    pub(crate) mqtt_discovery: Arc<RwLock<HashMap<String, integrations::MqttDiscoveryEntity>>>,
    pub(crate) bthome_counters: Arc<RwLock<HashMap<String, u32>>>,
    pub(crate) bluetooth_gatt_commands: Arc<RwLock<HashMap<String, BluetoothGattCommandTarget>>>,
    pub(crate) automation_trigger_memory: Arc<Mutex<HashMap<Uuid, AutomationTriggerMemory>>>,
    pub(crate) automation_run_tokens: Arc<Mutex<HashMap<Uuid, Uuid>>>,
    pub(crate) automation_run_locks: Arc<Mutex<HashMap<Uuid, Arc<Mutex<()>>>>>,
    pub(crate) pending_automations: Arc<RwLock<VecDeque<storage::PendingAutomationExecution>>>,
    pub(crate) energy_tariff: Arc<RwLock<EnergyTariffSettings>>,
    pub(crate) zigbee: zigbee::ZigbeeService,
    pub(crate) matter: matter::MatterService,
    pub(crate) thread: thread::ThreadService,
    pub(crate) apple_tv: apple_tv::AppleTvService,
    pub(crate) homekit: homekit::HomeKitService,
    pub(crate) zwave: zwave::ZWaveService,
    pub(crate) esphome: integrations::esphome::EspHomeService,
}

#[derive(Clone)]
pub(crate) struct IntegrationRuntimeState {
    pub(crate) bluetooth_status: Arc<RwLock<String>>,
    pub(crate) mqtt_status: Arc<RwLock<String>>,
    pub(crate) unifi_status: Arc<RwLock<String>>,
    pub(crate) protect_status: Arc<RwLock<String>>,
    pub(crate) generic_camera_status: Arc<RwLock<String>>,
    pub(crate) gdacs_status: Arc<RwLock<String>>,
    pub(crate) github_status: Arc<RwLock<String>>,
    pub(crate) smartthings_status: Arc<RwLock<String>>,
    pub(crate) switchbot_status: Arc<RwLock<String>>,
    pub(crate) switchbot_devices:
        Arc<RwLock<HashMap<String, integrations::switchbot::DeviceSnapshot>>>,
    pub(crate) tahoma_status: Arc<RwLock<String>>,
    pub(crate) tahoma_devices: Arc<RwLock<HashMap<String, integrations::tahoma::DeviceSnapshot>>>,
    pub(crate) flo_status: Arc<RwLock<String>>,
    pub(crate) flo_client: Arc<RwLock<Option<integrations::flo::Client>>>,
    pub(crate) flo_devices: Arc<RwLock<HashMap<String, integrations::flo::DeviceSnapshot>>>,
    pub(crate) doorbird_status: Arc<RwLock<String>>,
    pub(crate) doorbird_devices:
        Arc<RwLock<HashMap<String, integrations::doorbird::DeviceSnapshot>>>,
    pub(crate) doorbird_cameras: Arc<RwLock<Vec<CameraDevice>>>,
    pub(crate) nuki_status: Arc<RwLock<String>>,
    pub(crate) nuki_devices: Arc<RwLock<HashMap<String, integrations::nuki::DeviceSnapshot>>>,
    pub(crate) nuki_clients: Arc<RwLock<HashMap<String, Arc<integrations::nuki::Client>>>>,
    pub(crate) tuya_status: Arc<RwLock<String>>,
    pub(crate) smart_life_status: Arc<RwLock<String>>,
    pub(crate) tp_link_status: Arc<RwLock<String>>,
    pub(crate) reolink_status: Arc<RwLock<String>>,
    pub(crate) reolink_targets: Arc<RwLock<HashMap<String, integrations::reolink::ChannelTarget>>>,
    pub(crate) reolink_clients: Arc<RwLock<HashMap<String, Arc<integrations::reolink::Client>>>>,
    pub(crate) reolink_event_hosts: Arc<RwLock<HashSet<String>>>,
    pub(crate) reolink_event_supported_hosts: Arc<RwLock<HashSet<String>>>,
    pub(crate) roborock_status: Arc<RwLock<String>>,
    pub(crate) roborock_devices:
        Arc<RwLock<HashMap<String, integrations::roborock::DeviceSnapshot>>>,
    pub(crate) ring_status: Arc<RwLock<String>>,
    pub(crate) ring_devices: Arc<RwLock<HashMap<String, integrations::ring::DeviceSnapshot>>>,
    pub(crate) nest_status: Arc<RwLock<String>>,
    pub(crate) nest_devices: Arc<RwLock<HashMap<String, integrations::nest::DeviceSnapshot>>>,
    pub(crate) netatmo_status: Arc<RwLock<String>>,
    pub(crate) netatmo_devices: Arc<RwLock<HashMap<String, integrations::netatmo::DeviceSnapshot>>>,
    pub(crate) august_status: Arc<RwLock<String>>,
    pub(crate) yale_status: Arc<RwLock<String>>,
    pub(crate) august_devices: Arc<RwLock<HashMap<String, integrations::yalexs::DeviceSnapshot>>>,
    pub(crate) yale_devices: Arc<RwLock<HashMap<String, integrations::yalexs::DeviceSnapshot>>>,
    pub(crate) tfl_status: Arc<RwLock<String>>,
    pub(crate) tfl_overview: Arc<RwLock<Option<TflOverview>>>,
    pub(crate) rail_overviews: Arc<RwLock<Vec<RailOverview>>>,
    pub(crate) google_cast_status: Arc<RwLock<String>>,
    pub(crate) google_cast_devices:
        Arc<RwLock<HashMap<String, integrations::google_cast::GoogleCastDevice>>>,
    pub(crate) google_tts: integrations::google_translate::GoogleTtsStore,
    pub(crate) rest_status: Arc<RwLock<String>>,
    pub(crate) snmp_status: Arc<RwLock<String>>,
    pub(crate) shelly_status: Arc<RwLock<String>>,
    pub(crate) tasmota_status: Arc<RwLock<String>>,
    pub(crate) esphome_status: Arc<RwLock<String>>,
    pub(crate) wled_status: Arc<RwLock<String>>,
    pub(crate) hue_status: Arc<RwLock<String>>,
    pub(crate) ipp_status: Arc<RwLock<String>>,
    pub(crate) rpi_power_status: Arc<RwLock<String>>,
    pub(crate) roku_status: Arc<RwLock<String>>,
    pub(crate) psn_status: Arc<RwLock<String>>,
    pub(crate) psn_overview: Arc<RwLock<Option<integrations::psn::PsnOverview>>>,
    pub(crate) roku_devices: Arc<RwLock<HashMap<String, integrations::roku::RokuDevice>>>,
    pub(crate) samsung_tv: integrations::samsung_tv::SamsungTvService,
    pub(crate) wiz_status: Arc<RwLock<String>>,
    pub(crate) lifx_status: Arc<RwLock<String>>,
    pub(crate) upnp: UpnpState,
    pub(crate) sonos: SonosState,
    pub(crate) onvif: OnvifState,
    pub(crate) nut_status: Arc<RwLock<String>>,
    pub(crate) astronomy: Arc<RwLock<AstronomyState>>,
    pub(crate) protect_management_access: Arc<RwLock<ProtectManagementAccess>>,
    pub(crate) jellyfin_status: Arc<RwLock<String>>,
    pub(crate) weather_status: Arc<RwLock<String>>,
    pub(crate) ping_status: Arc<RwLock<String>>,
    pub(crate) wake_on_lan_status: Arc<RwLock<String>>,
    pub(crate) system_monitor_status: Arc<RwLock<String>>,
    pub(crate) local_sensors_status: Arc<RwLock<String>>,
    pub(crate) service_monitor_status: Arc<RwLock<String>>,
    pub(crate) usgs_earthquakes_status: Arc<RwLock<String>>,
    pub(crate) weather_forecast: Arc<RwLock<Option<WeatherForecast>>>,
}

impl AppState {
    pub(crate) fn new(bootstrap: Bootstrap, services: AppServices) -> Self {
        Self {
            home: Arc::new(RwLock::new(bootstrap.snapshot.home)),
            scenes: Arc::new(RwLock::new(bootstrap.snapshot.scenes)),
            automations: Arc::new(RwLock::new(bootstrap.snapshot.automations)),
            runs: Arc::new(RwLock::new(bootstrap.snapshot.runs)),
            notifications: Arc::new(RwLock::new(bootstrap.snapshot.notifications)),
            activity: Arc::new(RwLock::new(bootstrap.initial_activity)),
            calendar: Arc::new(RwLock::new(bootstrap.snapshot.calendar)),
            todos: Arc::new(RwLock::new(bootstrap.snapshot.todos)),
            context: Arc::new(RwLock::new(bootstrap.initial_context)),
            history: Arc::new(RwLock::new(VecDeque::with_capacity(10_000))),
            device_events: Arc::new(RwLock::new(VecDeque::with_capacity(1_000))),
            certifications: Arc::new(RwLock::new(bootstrap.snapshot.certifications)),
            cameras: Arc::new(RwLock::new(Vec::new())),
            generic_cameras: Arc::new(RwLock::new(Vec::new())),
            reolink_cameras: Arc::new(RwLock::new(Vec::new())),
            ring_cameras: Arc::new(RwLock::new(Vec::new())),
            nest_cameras: Arc::new(RwLock::new(Vec::new())),
            netatmo_cameras: Arc::new(RwLock::new(Vec::new())),
            august_cameras: Arc::new(RwLock::new(Vec::new())),
            yale_cameras: Arc::new(RwLock::new(Vec::new())),
            camera_events: Arc::new(RwLock::new(VecDeque::with_capacity(500))),
            protect_events_initialized: Arc::new(AtomicBool::new(false)),
            poe_loads: Arc::new(RwLock::new(Vec::new())),
            tx: services.realtime,
            automation_tx: services.automation,
            controller_tx: services.controller,
            adapter_tx: services.adapter,
            pool: bootstrap.pool,
            auth: bootstrap.auth,
            started_at: Utc::now(),
            previous_checkpoint_at: bootstrap.previous_checkpoint_at,
            config: Arc::new(ArcSwap::from_pointee(bootstrap.config)),
            config_path: bootstrap.config_path.map(Arc::new),
            config_write_lock: Arc::new(Mutex::new(())),
            nest_oauth_states: Arc::new(Mutex::new(HashMap::new())),
            netatmo_oauth_states: Arc::new(Mutex::new(HashMap::new())),
            yalexs_oauth_states: Arc::new(Mutex::new(HashMap::new())),
            discoveries: Arc::new(RwLock::new(VecDeque::with_capacity(200))),
            integration: IntegrationRuntimeState::default(),
            media: Arc::new(RwLock::new(empty_media_overview())),
            media_library: Arc::new(RwLock::new(Vec::new())),
            jellyfin_initialized: Arc::new(AtomicBool::new(false)),
            scene_restore_points: Arc::new(RwLock::new(bootstrap.snapshot.scene_restore_points)),
            unifi_session: Arc::new(Mutex::new(None)),
            network: Arc::new(RwLock::new(empty_network_overview())),
            mqtt_client: Arc::new(RwLock::new(None)),
            mqtt_discovery: Arc::new(RwLock::new(HashMap::new())),
            bthome_counters: Arc::new(RwLock::new(HashMap::new())),
            bluetooth_gatt_commands: Arc::new(RwLock::new(HashMap::new())),
            automation_trigger_memory: Arc::new(Mutex::new(HashMap::new())),
            automation_run_tokens: Arc::new(Mutex::new(HashMap::new())),
            automation_run_locks: Arc::new(Mutex::new(HashMap::new())),
            pending_automations: Arc::new(RwLock::new(bootstrap.snapshot.pending_automations)),
            energy_tariff: Arc::new(RwLock::new(bootstrap.snapshot.energy_tariff)),
            zigbee: services.zigbee,
            matter: services.matter,
            thread: services.thread,
            apple_tv: services.apple_tv,
            homekit: services.homekit,
            zwave: services.zwave,
            esphome: integrations::esphome::EspHomeService::default(),
        }
    }
}

impl std::ops::Deref for AppState {
    type Target = IntegrationRuntimeState;

    fn deref(&self) -> &Self::Target {
        &self.integration
    }
}

impl Default for IntegrationRuntimeState {
    fn default() -> Self {
        Self {
            bluetooth_status: status(),
            mqtt_status: status(),
            unifi_status: status(),
            protect_status: status(),
            generic_camera_status: status(),
            gdacs_status: status(),
            github_status: status(),
            smartthings_status: status(),
            switchbot_status: status(),
            switchbot_devices: Arc::new(RwLock::new(HashMap::new())),
            tahoma_status: status(),
            tahoma_devices: Arc::new(RwLock::new(HashMap::new())),
            flo_status: status(),
            flo_client: Arc::new(RwLock::new(None)),
            flo_devices: Arc::new(RwLock::new(HashMap::new())),
            doorbird_status: status(),
            doorbird_devices: Arc::new(RwLock::new(HashMap::new())),
            doorbird_cameras: Arc::new(RwLock::new(Vec::new())),
            nuki_status: status(),
            nuki_devices: Arc::new(RwLock::new(HashMap::new())),
            nuki_clients: Arc::new(RwLock::new(HashMap::new())),
            tuya_status: status(),
            smart_life_status: status(),
            tp_link_status: status(),
            reolink_status: status(),
            reolink_targets: Arc::new(RwLock::new(HashMap::new())),
            reolink_clients: Arc::new(RwLock::new(HashMap::new())),
            reolink_event_hosts: Arc::new(RwLock::new(HashSet::new())),
            reolink_event_supported_hosts: Arc::new(RwLock::new(HashSet::new())),
            roborock_status: status(),
            roborock_devices: Arc::new(RwLock::new(HashMap::new())),
            ring_status: status(),
            ring_devices: Arc::new(RwLock::new(HashMap::new())),
            nest_status: status(),
            nest_devices: Arc::new(RwLock::new(HashMap::new())),
            netatmo_status: status(),
            netatmo_devices: Arc::new(RwLock::new(HashMap::new())),
            august_status: status(),
            yale_status: status(),
            august_devices: Arc::new(RwLock::new(HashMap::new())),
            yale_devices: Arc::new(RwLock::new(HashMap::new())),
            tfl_status: status(),
            tfl_overview: Arc::new(RwLock::new(None)),
            rail_overviews: Arc::new(RwLock::new(Vec::new())),
            google_cast_status: status(),
            google_cast_devices: Arc::new(RwLock::new(HashMap::new())),
            google_tts: integrations::google_translate::GoogleTtsStore::default(),
            rest_status: status(),
            snmp_status: status(),
            shelly_status: status(),
            tasmota_status: status(),
            esphome_status: status(),
            wled_status: status(),
            hue_status: status(),
            ipp_status: status(),
            rpi_power_status: status(),
            roku_status: status(),
            psn_status: status(),
            psn_overview: Arc::new(RwLock::new(None)),
            roku_devices: Arc::new(RwLock::new(HashMap::new())),
            samsung_tv: integrations::samsung_tv::SamsungTvService::default(),
            wiz_status: status(),
            lifx_status: status(),
            upnp: UpnpState::default(),
            sonos: SonosState::default(),
            onvif: OnvifState::default(),
            nut_status: status(),
            astronomy: Arc::new(RwLock::new(AstronomyState::default())),
            protect_management_access: Arc::new(RwLock::new(ProtectManagementAccess::Unknown)),
            jellyfin_status: status(),
            weather_status: status(),
            ping_status: status(),
            wake_on_lan_status: status(),
            system_monitor_status: status(),
            local_sensors_status: status(),
            service_monitor_status: status(),
            usgs_earthquakes_status: status(),
            weather_forecast: Arc::new(RwLock::new(None)),
        }
    }
}

pub(crate) struct AstronomyState {
    pub(crate) moon_status: String,
    pub(crate) sun_status: String,
    pub(crate) sun_overview: Option<SunOverview>,
}

impl Default for AstronomyState {
    fn default() -> Self {
        Self {
            moon_status: "disabled".into(),
            sun_status: "unconfigured".into(),
            sun_overview: None,
        }
    }
}

fn status() -> Arc<RwLock<String>> {
    Arc::new(RwLock::new("disabled".into()))
}

fn empty_media_overview() -> MediaOverview {
    MediaOverview {
        status: "disabled".into(),
        server_name: None,
        version: None,
        sessions: vec![],
        updated_at: Utc::now(),
    }
}

fn empty_network_overview() -> NetworkOverview {
    NetworkOverview {
        generated_at: Utc::now(),
        status: "starting".into(),
        devices: vec![],
        clients: vec![],
        total_poe_power_w: 0.0,
        download_bps: 0.0,
        upload_bps: 0.0,
    }
}

#[derive(Clone)]
pub(crate) struct MqttPublisher {
    pub(crate) client: AsyncClient,
    pub(crate) topic_prefix: String,
}

#[derive(Clone)]
pub(crate) struct BluetoothGattCommandTarget {
    pub(crate) peripheral: Peripheral,
    pub(crate) characteristic: Characteristic,
    pub(crate) codec: config::BluetoothGattCharacteristicConfig,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_overviews_start_without_stale_external_data() {
        let media = empty_media_overview();
        let network = empty_network_overview();

        assert_eq!(media.status, "disabled");
        assert!(media.sessions.is_empty());
        assert_eq!(network.status, "starting");
        assert!(network.devices.is_empty());
        assert!(network.clients.is_empty());
    }
}
