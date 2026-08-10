use crate::domain::UserRole;
use anyhow::{Context, Result};
use argon2::PasswordHash;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub server: ServerConfig,
    pub auth: AuthConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub notifications: NotificationConfig,
    pub household: HouseholdConfig,
    pub mqtt: MqttConfig,
    pub unifi: UnifiConfig,
    pub jellyfin: JellyfinConfig,
    pub weather: WeatherConfig,
    pub ping: PingConfig,
    pub wake_on_lan: WakeOnLanConfig,
    pub system_monitor: SystemMonitorConfig,
    pub generic_camera: GenericCameraConfig,
    pub rest: RestConfig,
    pub nut: NutConfig,
    pub moon: MoonConfig,
    pub local_sensors: LocalSensorConfig,
    pub services: ServiceMonitorConfig,
    pub zigbee: ZigbeeConfig,
    pub matter: MatterConfig,
    pub homekit: HomeKitConfig,
    pub zwave: ZWaveConfig,
    pub bluetooth: BluetoothConfig,
    pub adapters: AdapterConfig,
    pub devices: DeviceConfig,
    pub schedules: Vec<ScheduleConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ServiceMonitorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub targets: Vec<ServiceTargetConfig>,
    pub recipe_targets: Vec<RecipeTargetConfig>,
}

impl Default for ServiceMonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 60,
            targets: Vec::new(),
            recipe_targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RecipeTargetConfig {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub password: String,
    pub webhook_secret: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServiceTargetConfig {
    pub id: String,
    pub name: String,
    pub kind: ServiceKind,
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub password: String,
}

impl Default for ServiceTargetConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: ServiceKind::Nextcloud,
            base_url: String::new(),
            token: String::new(),
            username: String::new(),
            password: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ServiceKind {
    Sonarr,
    Radarr,
    Lidarr,
    Sabnzbd,
    Tautulli,
    Octoprint,
    Immich,
    Nextcloud,
    Proxmoxve,
    Portainer,
    Glances,
    PiHole,
    Adguard,
    Github,
    GitlabCi,
    UptimeKuma,
    Emby,
    Seerr,
    Ombi,
    PaperlessNgx,
    Volumio,
    Owntone,
    Plex,
    UptimeRobot,
    Prometheus,
    Influxdb,
    Sentry,
    Cloudflare,
    Tailscale,
    Opnsense,
    Syncthing,
    Qbittorrent,
    MetNo,
    Openweathermap,
    Accuweather,
    Tomorrowio,
    Weatherflow,
    Nws,
    Buienradar,
    MeteoFrance,
    Aemet,
    Smhi,
    Ipma,
    Waqi,
    Airnow,
    Openuv,
    ForecastSolar,
    Bitcoin,
    Coinbase,
    Openexchangerates,
    AlphaVantage,
    Etherscan,
    Kraken,
    SteamOnline,
    Lastfm,
    Twitch,
    Youtube,
    Discogs,
    Reddit,
    Lichess,
    ChessCom,
    Iss,
    Opensky,
    UsgsEarthquakesFeed,
    Gdacs,
    Homewizard,
    Ecowitt,
    Airgradient,
    Airthings,
    Purpleair,
    AmbientStation,
    Luftdaten,
    AirvisualPro,
    Awair,
    Airly,
    Co2signal,
    Tibber,
    Sense,
    Smappee,
    Flume,
    Dropbox,
    Onedrive,
    OnedriveForBusiness,
    GoogleDrive,
    GoogleSheets,
    GoogleTasks,
    Todoist,
    Mealie,
    Tractive,
    Notion,
    GoogleMail,
    Fitbit,
    Withings,
    Dexcom,
    Monzo,
    Starlingbank,
    Nextdns,
    Duckdns,
    WazeTravelTime,
    GoogleTravelTime,
    HereTravelTime,
    SwissPublicTransport,
    NederlandseSpoorwegen,
    EnturPublicTransport,
    TransportNsw,
    UkTransport,
    LondonUnderground,
    Mta,
    Rejseplanen,
    Vasttrafik,
    Rmvtransport,
    Delijn,
    Nmbs,
    IrishRailTransport,
    Citybikes,
    EnphaseEnvoy,
    Fronius,
    Solaredge,
    Sma,
    GrowattServer,
    Powerwall,
    TeslaWallConnector,
    Wallbox,
    VictronGx,
    Homevolt,
    Solax,
    KostalPlenticore,
    Apsystems,
    Pvoutput,
    Iotawatt,
    Emoncms,
    Youless,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct AuthConfig {
    pub enabled: bool,
    pub session_hours: i64,
    pub max_attempts: usize,
    pub lockout_seconds: i64,
    pub users: Vec<AuthUserConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct AuthUserConfig {
    pub username: String,
    pub name: String,
    pub password_hash: String,
    pub role: UserRole,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            session_hours: 24,
            max_attempts: 5,
            lockout_seconds: 300,
            users: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ServerConfig {
    pub bind: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DatabaseConfig {
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct LoggingConfig {
    pub filter: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NotificationConfig {
    pub brrr: BrrrConfig,
    pub providers: Vec<NotificationProviderConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NotificationProviderConfig {
    pub id: String,
    pub enabled: bool,
    pub kind: NotificationProviderKind,
    pub base_url: String,
    pub token: String,
    pub secret: String,
    pub sender: String,
    pub recipient: String,
    pub topic: String,
}

impl Default for NotificationProviderConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            enabled: false,
            kind: NotificationProviderKind::Ntfy,
            base_url: String::new(),
            token: String::new(),
            secret: String::new(),
            sender: String::new(),
            recipient: String::new(),
            topic: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationProviderKind {
    Discord,
    Slack,
    TelegramBot,
    Pushover,
    Pushbullet,
    Ntfy,
    Apprise,
    Mailgun,
    Sendgrid,
    TwilioSms,
    ClicksendSms,
    Simplepush,
    Pushsafer,
    SignalMessenger,
    Matrix,
    Mastodon,
    Prowl,
    Join,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BrrrConfig {
    pub enabled: bool,
    pub webhook_key: String,
    pub title: String,
    pub sound: String,
    pub interruption_level: String,
    pub quiet_hours_interruption_level: String,
    pub critical_keywords: Vec<String>,
    pub time_sensitive_keywords: Vec<String>,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

impl Default for BrrrConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            webhook_key: String::new(),
            title: "Haven".into(),
            sound: "default".into(),
            interruption_level: "active".into(),
            quiet_hours_interruption_level: "passive".into(),
            critical_keywords: vec![
                "smoke".into(),
                "carbon monoxide".into(),
                "fire".into(),
                "water leak".into(),
                "intruder".into(),
            ],
            time_sensitive_keywords: vec![
                "door has been open".into(),
                "battery is low".into(),
                "alarm".into(),
            ],
            critical_volume: 1.0,
            max_attempts: 3,
            retry_seconds: 2,
            expiration_minutes: 15,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HouseholdConfig {
    pub away_grace_seconds: i64,
    pub network_presence_grace_seconds: i64,
    pub quiet_hours_start: u32,
    pub quiet_hours_end: u32,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub members: Vec<HouseholdMemberConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct HouseholdMemberConfig {
    pub id: String,
    pub name: String,
    pub network_client_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MqttConfig {
    pub enabled: bool,
    pub broker: String,
    pub username: String,
    pub password: String,
    pub zigbee2mqtt_topic: String,
    pub discovery_topic: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct UnifiConfig {
    pub enabled: bool,
    pub protect_enabled: bool,
    pub base_url: String,
    pub site: String,
    pub api_key: String,
    pub username: String,
    pub password: String,
    pub poll_seconds: u64,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct JellyfinConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub poll_seconds: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WeatherConfig {
    pub enabled: bool,
    pub provider: String,
    pub poll_seconds: u64,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "open_meteo".into(),
            poll_seconds: 900,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct PingConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub targets: Vec<PingTargetConfig>,
}

impl Default for PingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 2,
            targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct PingTargetConfig {
    pub address: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WakeOnLanConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub targets: Vec<WakeOnLanTargetConfig>,
}

impl Default for WakeOnLanConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 2,
            targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WakeOnLanTargetConfig {
    pub mac: String,
    pub name: String,
    pub host: String,
    pub broadcast: String,
    pub port: u16,
    pub secure_on: String,
}

impl Default for WakeOnLanTargetConfig {
    fn default() -> Self {
        Self {
            mac: String::new(),
            name: String::new(),
            host: String::new(),
            broadcast: "255.255.255.255".into(),
            port: 9,
            secure_on: String::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SystemMonitorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub name: String,
    pub disk_path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GenericCameraConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub cameras: Vec<GenericCameraTargetConfig>,
}

impl Default for GenericCameraConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            cameras: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GenericCameraTargetConfig {
    pub id: String,
    pub name: String,
    pub snapshot_url: String,
    pub username: String,
    pub password: String,
    pub bearer_token: String,
    pub headers: HashMap<String, String>,
    pub verify_tls: bool,
    pub width: u32,
    pub height: u32,
    pub fps: u16,
}

impl Default for GenericCameraTargetConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            snapshot_url: String::new(),
            username: String::new(),
            password: String::new(),
            bearer_token: String::new(),
            headers: HashMap::new(),
            verify_tls: true,
            width: 1280,
            height: 720,
            fps: 1,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RestConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub resources: Vec<RestResourceConfig>,
}

impl Default for RestConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 10,
            resources: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RestResourceConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub bearer_token: String,
    pub headers: HashMap<String, String>,
    pub verify_tls: bool,
    pub capabilities: Vec<RestCapabilityConfig>,
}

impl Default for RestResourceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            username: String::new(),
            password: String::new(),
            bearer_token: String::new(),
            headers: HashMap::new(),
            verify_tls: true,
            capabilities: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RestCapabilityConfig {
    pub kind: crate::domain::CapabilityKind,
    pub json_pointer: String,
    pub value_type: RestValueType,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub command: Option<RestCommandConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RestValueType {
    Number,
    Boolean,
    Text,
    TextList,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RestCommandConfig {
    pub url: String,
    pub method: String,
    #[serde(default)]
    pub value_field: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NutConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<NutDeviceConfig>,
}

impl Default for NutConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 5,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NutDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub ups: String,
    pub username: String,
    pub password: String,
}

impl Default for NutDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: "127.0.0.1".into(),
            port: 3493,
            ups: "ups".into(),
            username: String::new(),
            password: String::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MoonConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct LocalSensorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub uptime: bool,
    pub local_ip: bool,
    pub cpu_speed: bool,
    pub season: bool,
    pub version: bool,
    pub season_type: SeasonTrackingType,
    pub worldclocks: Vec<WorldClockConfig>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeasonTrackingType {
    Meteorological,
    Astronomical,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct WorldClockConfig {
    pub id: String,
    pub name: String,
    pub timezone: String,
    pub format: String,
}

impl Default for LocalSensorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            uptime: true,
            local_ip: true,
            cpu_speed: true,
            season: true,
            version: true,
            season_type: SeasonTrackingType::Meteorological,
            worldclocks: Vec::new(),
        }
    }
}

impl Default for MoonConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 3_600,
        }
    }
}

impl Default for SystemMonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            name: "Haven host".into(),
            disk_path: "/".into(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct AdapterConfig {
    pub enabled: bool,
    pub tokens: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ZigbeeConfig {
    pub enabled: bool,
    pub transport: String,
    pub baud_rate: u32,
    pub channel: u8,
    pub network_backup: String,
    pub ota_storage: String,
}

impl Default for ZigbeeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            transport: "serial:///dev/ttyUSB0".into(),
            baud_rate: 115_200,
            channel: 15,
            network_backup: "data/zigbee-network.json".into(),
            ota_storage: "data/zigbee-ota".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MatterConfig {
    pub enabled: bool,
    pub fabric_storage: String,
    pub paa_roots: String,
    pub cd_roots: String,
    pub allow_test_roots: bool,
    pub admin_vendor_id: u16,
    pub fabric_id: u64,
    pub commissioner_node_id: u64,
    pub thread_dataset_hex: String,
    pub wifi_ssid: String,
    pub wifi_password: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HomeKitConfig {
    pub enabled: bool,
    pub pairing_storage: String,
    pub discovery_seconds: u64,
}

impl Default for HomeKitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            pairing_storage: "data/homekit/controller.json".into(),
            discovery_seconds: 5,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ZWaveConfig {
    pub enabled: bool,
    pub serial_port: String,
    pub node_command: String,
    pub driver_script: String,
    pub cache_dir: String,
    pub network_backup: String,
    pub s2_access_control_key: String,
    pub s2_authenticated_key: String,
    pub s2_unauthenticated_key: String,
    pub s0_legacy_key: String,
    pub s2_lr_access_control_key: String,
    pub s2_lr_authenticated_key: String,
}

impl Default for ZWaveConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            serial_port: "/dev/ttyACM0".into(),
            node_command: "node".into(),
            driver_script: "../zwave-driver/driver.mjs".into(),
            cache_dir: "data/zwave/cache".into(),
            network_backup: "data/zwave/controller.nvm".into(),
            s2_access_control_key: String::new(),
            s2_authenticated_key: String::new(),
            s2_unauthenticated_key: String::new(),
            s0_legacy_key: String::new(),
            s2_lr_access_control_key: String::new(),
            s2_lr_authenticated_key: String::new(),
        }
    }
}

impl Default for MatterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fabric_storage: "data/matter/controller-state.bin".into(),
            paa_roots: String::new(),
            cd_roots: String::new(),
            allow_test_roots: false,
            admin_vendor_id: 0xFFF1,
            fabric_id: 1,
            commissioner_node_id: 1,
            thread_dataset_hex: String::new(),
            wifi_ssid: String::new(),
            wifi_password: String::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothConfig {
    pub enabled: bool,
    pub adapter: String,
    pub active_scan: bool,
    pub keys: HashMap<String, String>,
    pub gatt_devices: Vec<BluetoothGattDeviceConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothGattDeviceConfig {
    pub address: String,
    pub name: String,
    pub poll_seconds: u64,
    pub characteristics: Vec<BluetoothGattCharacteristicConfig>,
}

impl Default for BluetoothGattDeviceConfig {
    fn default() -> Self {
        Self {
            address: String::new(),
            name: "Bluetooth device".into(),
            poll_seconds: 30,
            characteristics: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothGattCharacteristicConfig {
    pub uuid: String,
    pub kind: crate::domain::CapabilityKind,
    pub format: BluetoothGattValueFormat,
    pub scale: f64,
    pub offset: f64,
    pub unit: String,
    pub writable: bool,
}

impl Default for BluetoothGattCharacteristicConfig {
    fn default() -> Self {
        Self {
            uuid: String::new(),
            kind: crate::domain::CapabilityKind::Count,
            format: BluetoothGattValueFormat::Uint8,
            scale: 1.0,
            offset: 0.0,
            unit: String::new(),
            writable: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BluetoothGattValueFormat {
    Boolean,
    Uint8,
    Uint16Le,
    Int16Le,
    Uint32Le,
    Int32Le,
    Float32Le,
    Utf8,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeviceConfig {
    pub availability_timeout_seconds: i64,
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            availability_timeout_seconds: 180,
        }
    }
}

impl Default for BluetoothConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            adapter: "auto".into(),
            active_scan: false,
            keys: HashMap::new(),
            gatt_devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ScheduleConfig {
    pub id: String,
    pub name: String,
    pub time: String,
    pub scene: String,
    pub enabled: bool,
    pub days: Vec<String>,
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            time: "22:30".into(),
            scene: String::new(),
            enabled: true,
            days: vec![],
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8080".into(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            filter: "backend=info,tower_http=info".into(),
        }
    }
}

impl Default for HouseholdConfig {
    fn default() -> Self {
        Self {
            away_grace_seconds: 900,
            network_presence_grace_seconds: 300,
            quiet_hours_start: 22,
            quiet_hours_end: 6,
            latitude: None,
            longitude: None,
            members: Vec::new(),
        }
    }
}

impl Default for MqttConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            broker: "mqtt://localhost:1883".into(),
            username: String::new(),
            password: String::new(),
            zigbee2mqtt_topic: "zigbee2mqtt".into(),
            discovery_topic: "homeassistant".into(),
        }
    }
}

impl Default for UnifiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            protect_enabled: true,
            base_url: "https://192.168.1.1".into(),
            site: "default".into(),
            api_key: String::new(),
            username: String::new(),
            password: String::new(),
            poll_seconds: 30,
            verify_tls: true,
        }
    }
}

impl Default for JellyfinConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "http://localhost:8096".into(),
            api_key: String::new(),
            poll_seconds: 10,
        }
    }
}

impl Config {
    pub fn load() -> Result<(Self, Option<PathBuf>)> {
        let explicit = std::env::args()
            .skip_while(|arg| arg != "--config")
            .nth(1)
            .map(PathBuf::from);
        let candidates = explicit
            .map(|path| vec![path])
            .unwrap_or_else(|| vec![PathBuf::from("haven.toml"), PathBuf::from("../haven.toml")]);
        let Some(path) = candidates.into_iter().find(|path| path.exists()) else {
            return Ok((Self::default(), None));
        };
        Ok((Self::load_path(&path)?, Some(path)))
    }

    pub fn load_path(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("could not read {}", path.display()))?;
        let config: Self = toml::from_str(&text)
            .with_context(|| format!("invalid configuration in {}", path.display()))?;
        config.validate(path)?;
        Ok(config)
    }

    pub fn save_path(&self, path: &Path) -> Result<()> {
        self.validate(path)?;
        let text = toml::to_string_pretty(self).context("could not serialize configuration")?;
        let temporary = path.with_extension("toml.tmp");
        std::fs::write(&temporary, text)
            .with_context(|| format!("could not write {}", temporary.display()))?;
        if let Ok(metadata) = std::fs::metadata(path) {
            std::fs::set_permissions(&temporary, metadata.permissions()).with_context(|| {
                format!("could not secure temporary config {}", temporary.display())
            })?;
        }
        std::fs::rename(&temporary, path)
            .with_context(|| format!("could not replace {}", path.display()))?;
        Ok(())
    }

    fn validate(&self, path: &Path) -> Result<()> {
        anyhow::ensure!(
            (1..=24 * 30).contains(&self.auth.session_hours),
            "{}: auth.session_hours must be between 1 and 720",
            path.display()
        );
        let mut provider_ids = std::collections::HashSet::new();
        for provider in &self.notifications.providers {
            anyhow::ensure!(
                !provider.id.is_empty()
                    && provider.id.len() <= 64
                    && provider
                        .id
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric()
                            || "_-".contains(character))
                    && provider_ids.insert(provider.id.to_ascii_lowercase())
                    && provider.base_url.len() <= 2_048
                    && provider.token.len() <= 2_048
                    && provider.secret.len() <= 2_048
                    && provider.sender.len() <= 512
                    && provider.recipient.len() <= 512
                    && provider.topic.len() <= 512
                    && (provider.base_url.is_empty()
                        || reqwest::Url::parse(&provider.base_url).is_ok_and(|url| {
                            matches!(url.scheme(), "http" | "https")
                                && url.username().is_empty()
                                && url.password().is_none()
                        })),
                "{}: notification providers require unique safe IDs, bounded fields, and credential-free HTTP(S) base URLs",
                path.display()
            );
            if provider.enabled {
                let has_base = !provider.base_url.trim().is_empty();
                let has_token = !provider.token.trim().is_empty();
                let has_secret = !provider.secret.trim().is_empty();
                let has_sender = !provider.sender.trim().is_empty();
                let has_recipient = !provider.recipient.trim().is_empty();
                let has_topic = !provider.topic.trim().is_empty();
                let complete = match provider.kind {
                    NotificationProviderKind::Discord | NotificationProviderKind::Slack => has_base,
                    NotificationProviderKind::TelegramBot => has_token && has_recipient,
                    NotificationProviderKind::Pushover => has_token && has_secret,
                    NotificationProviderKind::Pushbullet
                    | NotificationProviderKind::Simplepush
                    | NotificationProviderKind::Pushsafer
                    | NotificationProviderKind::Prowl => has_token,
                    NotificationProviderKind::Ntfy => has_topic,
                    NotificationProviderKind::Apprise => has_base && has_token,
                    NotificationProviderKind::Mailgun => {
                        has_base && has_token && has_sender && has_recipient
                    }
                    NotificationProviderKind::Sendgrid => has_token && has_sender && has_recipient,
                    NotificationProviderKind::TwilioSms => {
                        has_token && has_secret && has_sender && has_recipient
                    }
                    NotificationProviderKind::ClicksendSms => {
                        has_token && has_sender && has_recipient
                    }
                    NotificationProviderKind::SignalMessenger => has_sender && has_recipient,
                    NotificationProviderKind::Matrix => has_base && has_token && has_recipient,
                    NotificationProviderKind::Mastodon => has_base && has_token,
                    NotificationProviderKind::Join => has_token && has_recipient,
                };
                anyhow::ensure!(
                    complete,
                    "{}: enabled {:?} notification provider '{}' is missing required routing credentials",
                    path.display(),
                    provider.kind,
                    provider.id
                );
            }
        }
        anyhow::ensure!(
            (10..=86_400).contains(&self.services.poll_seconds),
            "{}: services.poll_seconds must be between 10 and 86400",
            path.display()
        );
        let mut service_ids = std::collections::HashSet::new();
        for target in &self.services.targets {
            let url = reqwest::Url::parse(&target.base_url).ok();
            anyhow::ensure!(
                !target.id.is_empty()
                    && target.id.len() <= 64
                    && target
                        .id
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric()
                            || "_-".contains(character))
                    && service_ids.insert(target.id.to_ascii_lowercase())
                    && !target.name.trim().is_empty()
                    && target.name.len() <= 100
                    && target.base_url.len() <= 2_048
                    && target.token.len() <= 2_048
                    && target.username.len() <= 256
                    && target.password.len() <= 2_048
                    && url.is_some_and(|url| {
                        matches!(url.scheme(), "http" | "https")
                            && url.username().is_empty()
                            && url.password().is_none()
                    }),
                "{}: service targets require unique safe IDs, names and credential-free HTTP(S) URLs",
                path.display()
            );
            if self.services.enabled {
                let has_token = !target.token.trim().is_empty();
                let has_credentials =
                    !target.username.trim().is_empty() && !target.password.trim().is_empty();
                let authenticated = match target.kind {
                    ServiceKind::Sonarr
                    | ServiceKind::Radarr
                    | ServiceKind::Lidarr
                    | ServiceKind::Sabnzbd
                    | ServiceKind::Tautulli
                    | ServiceKind::Octoprint
                    | ServiceKind::Immich
                    | ServiceKind::Proxmoxve
                    | ServiceKind::Seerr
                    | ServiceKind::Ombi
                    | ServiceKind::PaperlessNgx
                    | ServiceKind::Plex
                    | ServiceKind::UptimeRobot
                    | ServiceKind::Sentry
                    | ServiceKind::Cloudflare
                    | ServiceKind::Tailscale
                    | ServiceKind::Syncthing
                    | ServiceKind::Openweathermap
                    | ServiceKind::Accuweather
                    | ServiceKind::Tomorrowio
                    | ServiceKind::Weatherflow
                    | ServiceKind::MeteoFrance
                    | ServiceKind::Aemet
                    | ServiceKind::Waqi
                    | ServiceKind::Airnow
                    | ServiceKind::Openuv
                    | ServiceKind::Openexchangerates
                    | ServiceKind::AlphaVantage
                    | ServiceKind::Etherscan
                    | ServiceKind::SteamOnline
                    | ServiceKind::Lastfm
                    | ServiceKind::Youtube
                    | ServiceKind::Discogs
                    | ServiceKind::Reddit
                    | ServiceKind::Airthings
                    | ServiceKind::Purpleair
                    | ServiceKind::Awair
                    | ServiceKind::Airly
                    | ServiceKind::Co2signal
                    | ServiceKind::Tibber
                    | ServiceKind::Sense
                    | ServiceKind::Smappee => has_token,
                    ServiceKind::Dropbox
                    | ServiceKind::Onedrive
                    | ServiceKind::OnedriveForBusiness
                    | ServiceKind::GoogleDrive
                    | ServiceKind::GoogleSheets
                    | ServiceKind::GoogleTasks
                    | ServiceKind::Todoist
                    | ServiceKind::Mealie
                    | ServiceKind::Tractive
                    | ServiceKind::Notion
                    | ServiceKind::GoogleMail
                    | ServiceKind::Fitbit
                    | ServiceKind::Withings
                    | ServiceKind::Dexcom
                    | ServiceKind::Monzo
                    | ServiceKind::Starlingbank
                    | ServiceKind::Nextdns
                    | ServiceKind::Duckdns => has_token,
                    ServiceKind::GoogleTravelTime
                    | ServiceKind::HereTravelTime
                    | ServiceKind::NederlandseSpoorwegen
                    | ServiceKind::TransportNsw
                    | ServiceKind::UkTransport
                    | ServiceKind::Mta
                    | ServiceKind::Rejseplanen
                    | ServiceKind::Vasttrafik
                    | ServiceKind::Rmvtransport
                    | ServiceKind::Delijn => has_token,
                    ServiceKind::EnphaseEnvoy
                    | ServiceKind::Solaredge
                    | ServiceKind::GrowattServer
                    | ServiceKind::Powerwall
                    | ServiceKind::Wallbox
                    | ServiceKind::VictronGx
                    | ServiceKind::Homevolt
                    | ServiceKind::Solax
                    | ServiceKind::KostalPlenticore
                    | ServiceKind::Apsystems
                    | ServiceKind::Emoncms => has_token,
                    ServiceKind::Pvoutput => has_token && !target.username.trim().is_empty(),
                    ServiceKind::Adguard | ServiceKind::Opnsense | ServiceKind::Qbittorrent => {
                        has_credentials
                    }
                    ServiceKind::Nextcloud
                    | ServiceKind::Portainer
                    | ServiceKind::Glances
                    | ServiceKind::PiHole
                    | ServiceKind::Github
                    | ServiceKind::GitlabCi
                    | ServiceKind::UptimeKuma
                    | ServiceKind::Emby
                    | ServiceKind::Volumio
                    | ServiceKind::Owntone
                    | ServiceKind::Prometheus
                    | ServiceKind::Influxdb
                    | ServiceKind::MetNo
                    | ServiceKind::Nws
                    | ServiceKind::Buienradar
                    | ServiceKind::Smhi
                    | ServiceKind::Ipma
                    | ServiceKind::ForecastSolar
                    | ServiceKind::Bitcoin
                    | ServiceKind::Coinbase
                    | ServiceKind::Kraken
                    | ServiceKind::Lichess
                    | ServiceKind::ChessCom
                    | ServiceKind::Iss
                    | ServiceKind::Opensky
                    | ServiceKind::UsgsEarthquakesFeed
                    | ServiceKind::Gdacs => true,
                    ServiceKind::Twitch => has_token && !target.username.trim().is_empty(),
                    ServiceKind::Ecowitt | ServiceKind::AmbientStation => {
                        has_token && !target.password.trim().is_empty()
                    }
                    ServiceKind::Flume => has_token && !target.username.trim().is_empty(),
                    ServiceKind::Homewizard
                    | ServiceKind::Airgradient
                    | ServiceKind::Luftdaten
                    | ServiceKind::AirvisualPro => true,
                    ServiceKind::WazeTravelTime
                    | ServiceKind::SwissPublicTransport
                    | ServiceKind::EnturPublicTransport
                    | ServiceKind::LondonUnderground
                    | ServiceKind::Nmbs
                    | ServiceKind::IrishRailTransport
                    | ServiceKind::Citybikes => true,
                    ServiceKind::Fronius
                    | ServiceKind::Sma
                    | ServiceKind::TeslaWallConnector
                    | ServiceKind::Iotawatt
                    | ServiceKind::Youless => true,
                };
                anyhow::ensure!(
                    authenticated,
                    "{}: enabled {:?} service '{}' is missing required credentials",
                    path.display(),
                    target.kind,
                    target.id
                );
            }
        }
        crate::integration_recipes::validate_catalogue().with_context(|| {
            format!(
                "{}: compiled integration recipe catalogue is invalid",
                path.display()
            )
        })?;
        for target in &self.services.recipe_targets {
            let url = reqwest::Url::parse(&target.base_url).ok();
            let recipe = crate::integration_recipes::find(target.domain.trim());
            let delivery_valid = recipe.is_some_and(|recipe| match recipe.delivery {
                crate::integration_recipes::DeliveryKind::Poll => url.is_some_and(|url| {
                    matches!(url.scheme(), "http" | "https")
                        && url.username().is_empty()
                        && url.password().is_none()
                }),
                crate::integration_recipes::DeliveryKind::Webhook => {
                    target.base_url.trim().is_empty()
                        && (16..=512).contains(&target.webhook_secret.len())
                }
            });
            anyhow::ensure!(
                !target.id.is_empty()
                    && target.id.len() <= 64
                    && target
                        .id
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric()
                            || "_-".contains(character))
                    && service_ids.insert(target.id.to_ascii_lowercase())
                    && !target.name.trim().is_empty()
                    && target.name.len() <= 100
                    && target.domain.len() <= 100
                    && target.base_url.len() <= 2_048
                    && target.token.len() <= 2_048
                    && target.username.len() <= 256
                    && target.password.len() <= 2_048
                    && target.webhook_secret.len() <= 512
                    && delivery_valid
                    && recipe.is_some_and(|recipe| recipe.auth.credentials_present(
                        &target.token,
                        &target.username,
                        &target.password
                    )),
                "{}: recipe targets require a known domain, unique safe ID, name, valid delivery configuration and the recipe's credentials",
                path.display()
            );
        }
        anyhow::ensure!(
            (3..=20).contains(&self.auth.max_attempts),
            "{}: auth.max_attempts must be between 3 and 20",
            path.display()
        );
        anyhow::ensure!(
            (30..=86_400).contains(&self.auth.lockout_seconds),
            "{}: auth.lockout_seconds must be between 30 and 86400",
            path.display()
        );
        let mut usernames = std::collections::HashSet::new();
        for user in &self.auth.users {
            anyhow::ensure!(
                !user.username.trim().is_empty() && !user.name.trim().is_empty(),
                "{}: auth users require a username and name",
                path.display()
            );
            anyhow::ensure!(
                usernames.insert(user.username.to_lowercase()),
                "{}: auth usernames must be unique",
                path.display()
            );
            PasswordHash::new(&user.password_hash).map_err(|error| {
                anyhow::anyhow!("invalid password hash for {}: {error}", user.username)
            })?;
        }
        if self.auth.enabled {
            anyhow::ensure!(
                self.auth
                    .users
                    .iter()
                    .any(|user| user.role == UserRole::Owner),
                "{}: enabled authentication requires at least one owner",
                path.display()
            );
        }
        if self.adapters.enabled {
            anyhow::ensure!(
                !self.adapters.tokens.is_empty()
                    && self.adapters.tokens.iter().all(|token| token.len() >= 24),
                "{}: enabled adapters require at least one token of 24 or more characters",
                path.display()
            );
        }
        if self.unifi.enabled {
            anyhow::ensure!(
                self.unifi.base_url.starts_with("https://")
                    || self.unifi.base_url.starts_with("http://"),
                "{}: unifi.base_url must be an http or https URL",
                path.display()
            );
            anyhow::ensure!(
                !self.unifi.site.trim().is_empty(),
                "{}: unifi.site cannot be empty",
                path.display()
            );
            anyhow::ensure!(
                !self.unifi.api_key.trim().is_empty()
                    || (!self.unifi.username.trim().is_empty() && !self.unifi.password.is_empty()),
                "{}: enabled UniFi requires an API key or username and password",
                path.display()
            );
            anyhow::ensure!(
                (5..=3_600).contains(&self.unifi.poll_seconds),
                "{}: unifi.poll_seconds must be between 5 and 3600",
                path.display()
            );
        }
        if self.jellyfin.enabled {
            anyhow::ensure!(
                self.jellyfin.base_url.starts_with("https://")
                    || self.jellyfin.base_url.starts_with("http://"),
                "{}: jellyfin.base_url must be an http or https URL",
                path.display()
            );
            anyhow::ensure!(
                !self.jellyfin.api_key.trim().is_empty(),
                "{}: enabled Jellyfin requires an API key",
                path.display()
            );
            anyhow::ensure!(
                (5..=3_600).contains(&self.jellyfin.poll_seconds),
                "{}: jellyfin.poll_seconds must be between 5 and 3600",
                path.display()
            );
        }
        if self.notifications.brrr.enabled {
            anyhow::ensure!(
                self.notifications.brrr.webhook_key.starts_with("br_")
                    && self.notifications.brrr.webhook_key.len() >= 16,
                "{}: enabled brrr notifications require a webhook key from the brrr app",
                path.display()
            );
        }
        let valid_interruption =
            |value: &str| matches!(value, "passive" | "active" | "time-sensitive" | "critical");
        anyhow::ensure!(
            valid_interruption(&self.notifications.brrr.interruption_level)
                && valid_interruption(&self.notifications.brrr.quiet_hours_interruption_level)
                && (0.0..=1.0).contains(&self.notifications.brrr.critical_volume)
                && (1..=5).contains(&self.notifications.brrr.max_attempts)
                && (1..=60).contains(&self.notifications.brrr.retry_seconds)
                && (1..=1_440).contains(&self.notifications.brrr.expiration_minutes),
            "{}: brrr routing, retry, volume, or expiration settings are invalid",
            path.display()
        );
        anyhow::ensure!(
            self.household.away_grace_seconds >= 5,
            "{}: household.away_grace_seconds must be at least 5",
            path.display()
        );
        anyhow::ensure!(
            (30..=86_400).contains(&self.household.network_presence_grace_seconds),
            "{}: household.network_presence_grace_seconds must be between 30 and 86400",
            path.display()
        );
        let mut member_ids = std::collections::HashSet::new();
        let mut network_client_ids = std::collections::HashSet::new();
        for member in &self.household.members {
            anyhow::ensure!(
                !member.id.trim().is_empty()
                    && member
                        .id
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric()
                            || matches!(character, '-' | '_')),
                "{}: household member IDs must contain only letters, numbers, hyphens, or underscores",
                path.display()
            );
            anyhow::ensure!(
                !member.name.trim().is_empty(),
                "{}: household members require a name",
                path.display()
            );
            anyhow::ensure!(
                member_ids.insert(member.id.to_ascii_lowercase()),
                "{}: household member IDs must be unique",
                path.display()
            );
            anyhow::ensure!(
                !member.network_client_ids.is_empty()
                    && member
                        .network_client_ids
                        .iter()
                        .all(|id| !id.trim().is_empty()),
                "{}: household members require at least one network client ID",
                path.display()
            );
            for client_id in &member.network_client_ids {
                anyhow::ensure!(
                    network_client_ids.insert(client_id.to_ascii_lowercase()),
                    "{}: network client IDs can only belong to one household member",
                    path.display()
                );
            }
        }
        anyhow::ensure!(
            (11..=26).contains(&self.zigbee.channel),
            "zigbee.channel must be between 11 and 26"
        );
        anyhow::ensure!(
            !self.zigbee.network_backup.trim().is_empty(),
            "{}: zigbee.network_backup cannot be empty",
            path.display()
        );
        anyhow::ensure!(
            !self.zigbee.ota_storage.trim().is_empty(),
            "{}: zigbee.ota_storage cannot be empty",
            path.display()
        );
        anyhow::ensure!(
            !self.matter.fabric_storage.trim().is_empty(),
            "{}: matter.fabric_storage cannot be empty",
            path.display()
        );
        anyhow::ensure!(
            self.matter.fabric_id != 0 && self.matter.commissioner_node_id != 0,
            "{}: Matter fabric and commissioner node IDs must be non-zero",
            path.display()
        );
        if self.matter.enabled {
            anyhow::ensure!(
                self.matter.allow_test_roots
                    || (!self.matter.paa_roots.trim().is_empty()
                        && !self.matter.cd_roots.trim().is_empty()),
                "{}: enabled Matter requires paa_roots and cd_roots; allow_test_roots is only for development devices",
                path.display()
            );
        }
        if !self.matter.thread_dataset_hex.trim().is_empty() {
            anyhow::ensure!(
                hex::decode(self.matter.thread_dataset_hex.trim()).is_ok(),
                "{}: matter.thread_dataset_hex must be hexadecimal",
                path.display()
            );
        }
        anyhow::ensure!(
            self.matter.wifi_ssid.len() <= 32 && self.matter.wifi_password.len() <= 64,
            "{}: Matter Wi-Fi SSID/password exceed protocol limits",
            path.display()
        );
        anyhow::ensure!(
            !self.homekit.pairing_storage.trim().is_empty()
                && (1..=30).contains(&self.homekit.discovery_seconds),
            "{}: HomeKit requires pairing storage and a discovery window between 1 and 30 seconds",
            path.display()
        );
        anyhow::ensure!(
            !self.zwave.serial_port.trim().is_empty()
                && !self.zwave.node_command.trim().is_empty()
                && !self.zwave.driver_script.trim().is_empty()
                && !self.zwave.cache_dir.trim().is_empty()
                && !self.zwave.network_backup.trim().is_empty(),
            "{}: Z-Wave requires a serial port, driver command, driver script, cache directory, and backup path",
            path.display()
        );
        if self.zwave.enabled {
            let mut zwave_keys = std::collections::HashSet::new();
            for (label, key) in [
                ("S2 Access Control", &self.zwave.s2_access_control_key),
                ("S2 Authenticated", &self.zwave.s2_authenticated_key),
                ("S2 Unauthenticated", &self.zwave.s2_unauthenticated_key),
                ("S0 Legacy", &self.zwave.s0_legacy_key),
                (
                    "Long Range S2 Access Control",
                    &self.zwave.s2_lr_access_control_key,
                ),
                (
                    "Long Range S2 Authenticated",
                    &self.zwave.s2_lr_authenticated_key,
                ),
            ] {
                anyhow::ensure!(
                    hex::decode(key).is_ok_and(|bytes| bytes.len() == 16),
                    "{}: Z-Wave {label} key must contain exactly 32 hexadecimal characters",
                    path.display()
                );
                anyhow::ensure!(
                    zwave_keys.insert(key.to_ascii_lowercase()),
                    "{}: every Z-Wave security class must use a distinct key",
                    path.display()
                );
            }
        }
        anyhow::ensure!(
            self.household.quiet_hours_start < 24 && self.household.quiet_hours_end < 24,
            "{}: quiet hours must be between 0 and 23",
            path.display()
        );
        anyhow::ensure!(
            self.household.latitude.is_some() == self.household.longitude.is_some(),
            "{}: household latitude and longitude must be configured together",
            path.display()
        );
        if let (Some(latitude), Some(longitude)) =
            (self.household.latitude, self.household.longitude)
        {
            anyhow::ensure!(
                (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude),
                "{}: household coordinates are outside valid bounds",
                path.display()
            );
        }
        anyhow::ensure!(
            self.devices.availability_timeout_seconds >= 10,
            "{}: devices.availability_timeout_seconds must be at least 10",
            path.display()
        );
        anyhow::ensure!(
            self.weather.provider == "open_meteo"
                && (300..=86_400).contains(&self.weather.poll_seconds),
            "{}: weather requires provider open_meteo and a poll interval between 300 and 86400 seconds",
            path.display()
        );
        anyhow::ensure!(
            (5..=3_600).contains(&self.ping.poll_seconds)
                && (1..=30).contains(&self.ping.timeout_seconds),
            "{}: ping poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
            path.display()
        );
        let mut ping_addresses = std::collections::HashSet::new();
        for target in &self.ping.targets {
            anyhow::ensure!(
                !target.address.trim().is_empty()
                    && target.address.len() <= 253
                    && !target.name.trim().is_empty()
                    && target.name.len() <= 100
                    && !target.address.chars().any(char::is_whitespace),
                "{}: ping targets require a hostname/address and name",
                path.display()
            );
            anyhow::ensure!(
                ping_addresses.insert(target.address.to_ascii_lowercase()),
                "{}: ping target addresses must be unique",
                path.display()
            );
        }
        anyhow::ensure!(
            (5..=3_600).contains(&self.wake_on_lan.poll_seconds)
                && (1..=30).contains(&self.wake_on_lan.timeout_seconds),
            "{}: wake_on_lan poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
            path.display()
        );
        let mut wake_macs = std::collections::HashSet::new();
        for target in &self.wake_on_lan.targets {
            anyhow::ensure!(
                !target.name.trim().is_empty()
                    && target.name.len() <= 100
                    && crate::integrations::wake_on_lan::parse_mac(&target.mac).is_some()
                    && target.broadcast.parse::<std::net::Ipv4Addr>().is_ok()
                    && target.port > 0
                    && (target.secure_on.is_empty()
                        || crate::integrations::wake_on_lan::parse_mac(&target.secure_on)
                            .is_some())
                    && (target.host.is_empty()
                        || (target.host.len() <= 253
                            && !target.host.chars().any(char::is_whitespace))),
                "{}: Wake-on-LAN targets require a name, valid MAC/broadcast/port, optional six-byte SecureOn value, and optional host",
                path.display()
            );
            anyhow::ensure!(
                wake_macs.insert(crate::integrations::wake_on_lan::normalise_mac(&target.mac)),
                "{}: Wake-on-LAN target MAC addresses must be unique",
                path.display()
            );
        }
        anyhow::ensure!(
            (5..=3_600).contains(&self.system_monitor.poll_seconds)
                && !self.system_monitor.name.trim().is_empty()
                && self.system_monitor.name.len() <= 100
                && !self.system_monitor.disk_path.trim().is_empty(),
            "{}: system_monitor requires a name, disk path, and poll interval between 5 and 3600 seconds",
            path.display()
        );
        anyhow::ensure!(
            (5..=3_600).contains(&self.generic_camera.poll_seconds),
            "{}: generic_camera poll_seconds must be between 5 and 3600",
            path.display()
        );
        let mut camera_ids = std::collections::HashSet::new();
        for camera in &self.generic_camera.cameras {
            let id_valid = !camera.id.is_empty()
                && camera.id.len() <= 80
                && camera.id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
                });
            anyhow::ensure!(
                id_valid
                    && camera_ids.insert(camera.id.to_ascii_lowercase())
                    && !camera.name.trim().is_empty()
                    && camera.name.len() <= 100
                    && reqwest::Url::parse(&camera.snapshot_url)
                        .is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
                    && camera.username.is_empty() == camera.password.is_empty()
                    && (camera.bearer_token.is_empty() || camera.username.is_empty())
                    && (160..=7680).contains(&camera.width)
                    && (90..=4320).contains(&camera.height)
                    && (1..=60).contains(&camera.fps)
                    && camera.headers.len() <= 32
                    && camera.headers.iter().all(|(name, value)| {
                        name.len() <= 100
                            && value.len() <= 4096
                            && reqwest::header::HeaderName::from_bytes(name.as_bytes()).is_ok()
                            && reqwest::header::HeaderValue::from_str(value).is_ok()
                    }),
                "{}: generic cameras require a unique safe id, name, HTTP(S) snapshot URL, one authentication method, valid dimensions and safe headers",
                path.display()
            );
        }
        anyhow::ensure!(
            (5..=3_600).contains(&self.rest.poll_seconds)
                && (1..=60).contains(&self.rest.timeout_seconds),
            "{}: rest poll_seconds must be 5..3600 and timeout_seconds must be 1..60",
            path.display()
        );
        let mut resource_ids = std::collections::HashSet::new();
        for resource in &self.rest.resources {
            let id_valid = !resource.id.is_empty()
                && resource.id.len() <= 80
                && resource.id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
                });
            let headers_valid = resource.headers.len() <= 32
                && resource.headers.iter().all(|(name, value)| {
                    name.len() <= 100
                        && value.len() <= 4096
                        && reqwest::header::HeaderName::from_bytes(name.as_bytes()).is_ok()
                        && reqwest::header::HeaderValue::from_str(value).is_ok()
                });
            anyhow::ensure!(
                id_valid
                    && resource_ids.insert(resource.id.to_ascii_lowercase())
                    && !resource.name.trim().is_empty()
                    && resource.name.len() <= 100
                    && reqwest::Url::parse(&resource.url)
                        .is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
                    && resource.username.is_empty() == resource.password.is_empty()
                    && (resource.bearer_token.is_empty() || resource.username.is_empty())
                    && headers_valid
                    && !resource.capabilities.is_empty()
                    && resource.capabilities.len() <= 128,
                "{}: REST resources require a unique safe id, name, HTTP(S) URL, one authentication method, safe headers and capabilities",
                path.display()
            );
            let mut kinds = std::collections::HashSet::new();
            for capability in &resource.capabilities {
                let kind = serde_json::to_string(&capability.kind)
                    .context("could not validate REST capability kind")?;
                let command_valid = capability.command.as_ref().is_none_or(|command| {
                    matches!(
                        command.method.to_ascii_uppercase().as_str(),
                        "POST" | "PUT" | "PATCH"
                    ) && reqwest::Url::parse(&command.url)
                        .is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
                        && command
                            .value_field
                            .as_ref()
                            .is_none_or(|field| !field.trim().is_empty() && field.len() <= 100)
                        && command.headers.len() <= 32
                        && command.headers.iter().all(|(name, value)| {
                            name.len() <= 100
                                && value.len() <= 4096
                                && reqwest::header::HeaderName::from_bytes(name.as_bytes()).is_ok()
                                && reqwest::header::HeaderValue::from_str(value).is_ok()
                        })
                });
                anyhow::ensure!(
                    kinds.insert(kind)
                        && capability.json_pointer.len() <= 512
                        && (capability.json_pointer.is_empty()
                            || capability.json_pointer.starts_with('/'))
                        && capability.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
                        && capability.options.len() <= 128
                        && capability.options.iter().all(|option| option.len() <= 100)
                        && command_valid,
                    "{}: REST capabilities require unique kinds, a JSON Pointer, bounded units/options and a safe optional command",
                    path.display()
                );
            }
        }
        anyhow::ensure!(
            (5..=3_600).contains(&self.nut.poll_seconds)
                && (1..=30).contains(&self.nut.timeout_seconds),
            "{}: nut poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
            path.display()
        );
        let mut nut_ids = std::collections::HashSet::new();
        for device in &self.nut.devices {
            let safe_token = |value: &str, max: usize| {
                !value.is_empty()
                    && value.len() <= max
                    && value.chars().all(|character| {
                        character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
                    })
            };
            anyhow::ensure!(
                safe_token(&device.id, 80)
                    && nut_ids.insert(device.id.to_ascii_lowercase())
                    && !device.name.trim().is_empty()
                    && device.name.len() <= 100
                    && !device.host.trim().is_empty()
                    && device.host.len() <= 253
                    && !device.host.chars().any(char::is_whitespace)
                    && device.port > 0
                    && safe_token(&device.ups, 100)
                    && device.username.len() <= 100
                    && device.password.len() <= 4096
                    && !device.username.contains(['\r', '\n'])
                    && !device.password.contains(['\r', '\n'])
                    && device.username.is_empty() == device.password.is_empty(),
                "{}: NUT devices require a unique safe id, name, host/port, UPS name and optional username/password pair",
                path.display()
            );
        }
        anyhow::ensure!(
            (60..=86_400).contains(&self.moon.poll_seconds),
            "{}: moon.poll_seconds must be between 60 and 86400",
            path.display()
        );
        anyhow::ensure!(
            (5..=3_600).contains(&self.local_sensors.poll_seconds),
            "{}: local_sensors.poll_seconds must be between 5 and 3600",
            path.display()
        );
        let mut worldclock_ids = std::collections::HashSet::new();
        for clock in &self.local_sensors.worldclocks {
            let safe_id = !clock.id.is_empty()
                && clock.id.len() <= 80
                && clock.id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
                });
            anyhow::ensure!(
                safe_id
                    && worldclock_ids.insert(clock.id.to_ascii_lowercase())
                    && !clock.name.trim().is_empty()
                    && clock.name.len() <= 100
                    && clock.timezone.parse::<chrono_tz::Tz>().is_ok()
                    && !clock.format.is_empty()
                    && clock.format.len() <= 100,
                "{}: world clocks require a unique safe id, name, IANA timezone and bounded format",
                path.display()
            );
        }
        for schedule in &self.schedules {
            anyhow::ensure!(
                !schedule.id.trim().is_empty(),
                "schedule id cannot be empty"
            );
            anyhow::ensure!(
                !schedule.scene.trim().is_empty(),
                "schedule scene cannot be empty"
            );
            chrono::NaiveTime::parse_from_str(&schedule.time, "%H:%M")
                .with_context(|| format!("schedule {} has invalid time", schedule.id))?;
        }
        for (address, key) in &self.bluetooth.keys {
            anyhow::ensure!(
                hex::decode(key).is_ok_and(|bytes| bytes.len() == 16),
                "bluetooth key for {address} must contain exactly 32 hexadecimal characters"
            );
        }
        let mut gatt_addresses = std::collections::HashSet::new();
        for device in &self.bluetooth.gatt_devices {
            anyhow::ensure!(
                !device.address.trim().is_empty()
                    && !device.name.trim().is_empty()
                    && (5..=3_600).contains(&device.poll_seconds),
                "Bluetooth GATT devices require address, name, and a poll interval between 5 and 3600 seconds"
            );
            anyhow::ensure!(
                gatt_addresses.insert(device.address.to_ascii_lowercase()),
                "Bluetooth GATT device addresses must be unique"
            );
            for characteristic in &device.characteristics {
                anyhow::ensure!(
                    uuid::Uuid::parse_str(&characteristic.uuid).is_ok()
                        && characteristic.scale.is_finite()
                        && characteristic.offset.is_finite()
                        && characteristic.unit.len() <= 24,
                    "Bluetooth GATT characteristics require a UUID, finite codec values, and a short unit"
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_config_uses_defaults() {
        let config: Config =
            toml::from_str("[household]\naway_grace_seconds = 60").expect("valid test config");
        assert_eq!(config.household.away_grace_seconds, 60);
        assert_eq!(config.household.network_presence_grace_seconds, 300);
        assert_eq!(config.server.bind, "0.0.0.0:8080");
        assert!(!config.notifications.brrr.enabled);
    }

    #[test]
    fn saved_configuration_round_trips_integration_changes() {
        let path = std::env::temp_dir().join(format!("haven-config-{}.toml", uuid::Uuid::new_v4()));
        let mut config = Config::default();
        config.zigbee.enabled = true;
        config.zigbee.transport = "tcp://10.0.0.20:6638".into();
        config.bluetooth.enabled = true;
        config.bluetooth.active_scan = true;

        config.save_path(&path).expect("save test configuration");
        let loaded = Config::load_path(&path).expect("reload test configuration");
        std::fs::remove_file(&path).expect("remove test configuration");

        assert_eq!(loaded, config);
    }

    #[test]
    fn enabled_zwave_requires_every_security_key() {
        let mut config = Config::default();
        config.zwave.enabled = true;
        assert!(config.validate(Path::new("test.toml")).is_err());
        config.zwave.s2_access_control_key = "00112233445566778899aabbccddeeff".into();
        config.zwave.s2_authenticated_key = "10112233445566778899aabbccddeeff".into();
        config.zwave.s2_unauthenticated_key = "20112233445566778899aabbccddeeff".into();
        config.zwave.s0_legacy_key = "30112233445566778899aabbccddeeff".into();
        config.zwave.s2_lr_access_control_key = "40112233445566778899aabbccddeeff".into();
        config.zwave.s2_lr_authenticated_key = "50112233445566778899aabbccddeeff".into();
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn household_members_are_validated_for_stable_network_identity() {
        let configured: Config = toml::from_str(
            r#"[household]
    network_presence_grace_seconds = 600

    [[household.members]]
    id = "luna"
    name = "Luna"
    network_client_ids = ["client:phone"]"#,
        )
        .expect("valid household member config");
        assert_eq!(configured.household.members[0].name, "Luna");
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let duplicate: Config = toml::from_str(
            r#"[[household.members]]
    id = "luna"
    name = "Luna"
    network_client_ids = ["client:phone"]

    [[household.members]]
    id = "guest"
    name = "Guest"
    network_client_ids = ["CLIENT:PHONE"]"#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn solar_coordinates_must_be_complete_and_bounded() {
        let incomplete: Config =
            toml::from_str("[household]\nlatitude = 51.5").expect("valid TOML shape");
        assert!(incomplete.validate(Path::new("test.toml")).is_err());
        let complete: Config =
            toml::from_str("[household]\nlatitude = 51.5074\nlongitude = -0.1278")
                .expect("valid coordinates");
        assert!(complete.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn local_observability_integrations_are_validated() {
        let valid: Config = toml::from_str(
            r#"[weather]
    enabled = true

    [ping]
    enabled = true
    poll_seconds = 30
    timeout_seconds = 2

    [[ping.targets]]
    address = "10.0.0.1"
    name = "Gateway"

    [system_monitor]
    enabled = true
    name = "Haven host"
    disk_path = "/"

    [wake_on_lan]
    enabled = true

    [[wake_on_lan.targets]]
    mac = "00:11:22:AA:BB:CC"
    name = "Storage server"
    host = "10.0.0.20""#,
        )
        .expect("valid integration config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let duplicate: Config = toml::from_str(
            r#"[[ping.targets]]
    address = "gateway.local"
    name = "Gateway"

    [[ping.targets]]
    address = "GATEWAY.LOCAL"
    name = "Duplicate""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());

        let invalid_wake: Config = toml::from_str(
            r#"[[wake_on_lan.targets]]
    mac = "invalid"
    name = "Storage server""#,
        )
        .expect("valid TOML shape");
        assert!(invalid_wake.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn rest_resources_require_typed_pointers_and_safe_commands() {
        let valid: Config = toml::from_str(
            r#"[rest]
    enabled = true

    [[rest.resources]]
    id = "air-monitor"
    name = "Air monitor"
    url = "http://10.0.0.40/state"

    [[rest.resources.capabilities]]
    kind = "temperature"
    json_pointer = "/climate/temperature"
    value_type = "number"
    unit = "°C"

    [rest.resources.capabilities.command]
    url = "http://10.0.0.40/target"
    method = "PUT"
    value_field = "value""#,
        )
        .expect("valid REST config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let unsafe_method: Config = toml::from_str(
            r#"[[rest.resources]]
    id = "air-monitor"
    name = "Air monitor"
    url = "http://10.0.0.40/state"

    [[rest.resources.capabilities]]
    kind = "temperature"
    json_pointer = "not-a-pointer"
    value_type = "number"

    [rest.resources.capabilities.command]
    url = "http://10.0.0.40/target"
    method = "DELETE""#,
        )
        .expect("valid TOML shape");
        assert!(unsafe_method.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn nut_devices_require_safe_protocol_tokens_and_auth_pairs() {
        let valid: Config = toml::from_str(
            r#"[nut]
    enabled = true

    [[nut.devices]]
    id = "rack-ups"
    name = "Rack UPS"
    host = "10.0.0.50"
    ups = "main"
    username = "haven"
    password = "secret""#,
        )
        .expect("valid NUT config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let injected: Config = toml::from_str(
            r#"[[nut.devices]]
    id = "rack-ups"
    name = "Rack UPS"
    host = "10.0.0.50"
    ups = "main\nLIST UPS""#,
        )
        .expect("valid TOML shape");
        assert!(injected.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn moon_polling_is_bounded_for_hot_reload() {
        let mut config = Config::default();
        config.moon.enabled = true;
        config.moon.poll_seconds = 60;
        assert!(config.validate(Path::new("test.toml")).is_ok());
        config.moon.poll_seconds = 1;
        assert!(config.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn bluetooth_keys_are_hot_reloadable_config_values() {
        let config: Config = toml::from_str(
                "[bluetooth]\nenabled = true\n[bluetooth.keys]\n\"A5:80:8F:E6:48:54\" = \"231d39c1d7cc1ab1aee224cd096db932\"",
            )
            .expect("valid encrypted sensor config");
        assert_eq!(config.bluetooth.keys.len(), 1);
        assert!(config.validate(Path::new("test.toml")).is_ok());
        let mut invalid = config;
        invalid
            .bluetooth
            .keys
            .insert("sensor".into(), "not-a-key".into());
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn brrr_requires_a_webhook_key_when_enabled() {
        let configured: Config = toml::from_str(
            "[notifications.brrr]\nenabled = true\nwebhook_key = 'br_usr_1234567890123456'",
        )
        .expect("valid notification config");
        assert_eq!(configured.notifications.brrr.title, "Haven");
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let missing: Config =
            toml::from_str("[notifications.brrr]\nenabled = true").expect("valid TOML shape");
        assert!(missing.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn notification_provider_routes_are_hot_reloadable_and_validated() {
        let configured: Config = toml::from_str(
            r#"[[notifications.providers]]
    id = "family"
    enabled = true
    kind = "ntfy"
    base_url = "https://ntfy.example.test"
    topic = "haven"

    [[notifications.providers]]
    id = "chat"
    enabled = true
    kind = "discord"
    base_url = "https://discord.example.test/webhook""#,
        )
        .expect("valid provider config");
        assert_eq!(configured.notifications.providers.len(), 2);
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let duplicate: Config = toml::from_str(
            r#"[[notifications.providers]]
    id = "chat"
    kind = "discord"

    [[notifications.providers]]
    id = "CHAT"
    kind = "slack""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());

        let incomplete: Config = toml::from_str(
            r#"[[notifications.providers]]
    id = "sms"
    enabled = true
    kind = "twilio_sms"
    token = "account-sid""#,
        )
        .expect("valid TOML shape");
        assert!(incomplete.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn native_service_targets_are_hot_reloadable_and_validated() {
        let configured: Config = toml::from_str(
            r#"[services]
    enabled = true
    poll_seconds = 30

    [[services.targets]]
    id = "sonarr"
    name = "Sonarr"
    kind = "sonarr"
    base_url = "http://10.0.0.20:8989"
    token = "api-key"

    [[services.targets]]
    id = "nextcloud"
    name = "Nextcloud"
    kind = "nextcloud"
    base_url = "https://cloud.example.test""#,
        )
        .expect("valid service config");
        assert_eq!(configured.services.targets.len(), 2);
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let missing_token: Config = toml::from_str(
            r#"[services]
    enabled = true

    [[services.targets]]
    id = "sonarr"
    name = "Sonarr"
    kind = "sonarr"
    base_url = "http://10.0.0.20:8989""#,
        )
        .expect("valid TOML shape");
        assert!(missing_token.validate(Path::new("test.toml")).is_err());

        let recipe: Config = toml::from_str(
            r#"[services]
    enabled = true

    [[services.recipe_targets]]
    id = "transmission"
    name = "Transmission"
    domain = "transmission"
    base_url = "http://10.0.0.20:9091"
    username = "haven"
    password = "secret""#,
        )
        .expect("valid recipe service config");
        assert!(recipe.validate(Path::new("test.toml")).is_ok());

        let webhook: Config = toml::from_str(
            r#"[services]
    enabled = true

    [[services.recipe_targets]]
    id = "abode"
    name = "Abode"
    domain = "abode"
    webhook_secret = "sixteen-byte-secret""#,
        )
        .expect("valid webhook recipe config");
        assert!(webhook.validate(Path::new("test.toml")).is_ok());

        let missing_webhook_secret: Config = toml::from_str(
            r#"[services]
    enabled = true

    [[services.recipe_targets]]
    id = "abode"
    name = "Abode"
    domain = "abode""#,
        )
        .expect("valid TOML shape");
        assert!(
            missing_webhook_secret
                .validate(Path::new("test.toml"))
                .is_err()
        );
    }

    #[test]
    fn matter_requires_explicit_attestation_trust() {
        let production: Config = toml::from_str(
            "[matter]\nenabled = true\npaa_roots = 'certs/paa'\ncd_roots = 'certs/cd'",
        )
        .expect("valid Matter config");
        assert!(production.validate(Path::new("test.toml")).is_ok());

        let unsafe_default: Config =
            toml::from_str("[matter]\nenabled = true").expect("valid TOML shape");
        assert!(unsafe_default.validate(Path::new("test.toml")).is_err());

        let development: Config = toml::from_str(
            "[matter]\nenabled = true\nallow_test_roots = true\nthread_dataset_hex = '0a0b'",
        )
        .expect("valid development config");
        assert!(development.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn unifi_configuration_requires_credentials_when_enabled() {
        let missing: Config =
            toml::from_str("[unifi]\nenabled = true").expect("valid config shape");
        assert!(missing.validate(Path::new("test.toml")).is_err());
        let configured: Config = toml::from_str(
                "[unifi]\nenabled = true\nbase_url = 'https://unifi.local'\napi_key = 'secret'\npoll_seconds = 15",
            )
            .expect("valid config");
        assert!(configured.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn enabled_auth_requires_a_valid_owner() {
        let without_owner: Config = toml::from_str(
            r#"[auth]
    enabled = true
    session_hours = 24"#,
        )
        .expect("valid syntax");
        assert!(without_owner.validate(Path::new("test.toml")).is_err());

        let with_owner: Config = toml::from_str(
                r#"[auth]
    enabled = true
    session_hours = 24

    [[auth.users]]
    username = "luna"
    name = "Luna"
    password_hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0c2FsdA$Z1yP8xlQ120iJzIN2A7V6bu9a3E8NeJHx0VjUdHYN8M"
    role = "owner""#,
            )
            .expect("valid auth config");
        assert!(with_owner.validate(Path::new("test.toml")).is_ok());
    }
}
