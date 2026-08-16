use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

mod apple_tv;
mod authentication;
mod bluetooth;
mod bosch_shc;
mod doorbird;
mod energy;
mod esphome;
mod flo;
mod gdacs;
mod generic_camera;
mod github;
mod google_cast;
mod google_translate;
mod homekit;
mod household;
mod hue;
mod ipp;
mod lifx;
mod local_sensors;
mod matter;
mod moon;
mod nest;
mod netatmo;
mod notifications;
mod nuki;
mod nut;
mod onvif;
mod ping;
mod psn;
mod rail;
mod reolink;
mod rest;
mod ring;
mod roborock;
mod roku;
mod rpi_power;
mod samsung_tv;
mod services;
mod shelly;
mod smartthings;
mod snmp;
mod snmp_tracker;
mod sonos;
mod switchbot;
mod system_monitor;
mod tahoma;
mod tasmota;
mod tfl;
mod thread;
mod tp_link;
mod tuya_cloud;
mod unifi;
mod upnp;
mod usgs_earthquakes;
mod validation;
mod wake_on_lan;
mod weather;
mod wiz;
mod wled;
mod yalexs;
mod zigbee;
mod zwave;
pub use bosch_shc::*;
pub use doorbird::*;
pub use flo::*;
pub use homekit::*;
pub use household::*;
pub use hue::*;
pub use local_sensors::*;
pub use matter::*;
pub use moon::*;
pub use nest::*;
pub use netatmo::*;
pub(crate) use notifications::route_complete;
pub use notifications::*;
pub use nuki::*;
pub use nut::*;
pub use onvif::*;
pub use ping::*;
pub use psn::*;
pub use rail::*;
pub use reolink::*;
pub use rest::*;
pub use ring::*;
pub use roborock::*;
pub use roku::*;
pub use rpi_power::*;
pub use samsung_tv::*;
pub use services::*;
pub use shelly::*;
pub use smartthings::*;
pub use snmp::*;
pub use snmp_tracker::*;
pub use sonos::*;
pub use switchbot::*;
pub use system_monitor::*;
pub use tahoma::*;
pub use tasmota::*;
pub use tfl::*;
pub use thread::*;
pub use tp_link::*;
pub use tuya_cloud::*;
pub use weather::*;
pub use wiz::*;
pub use wled::*;
pub use yalexs::*;
pub use zigbee::*;
pub use zwave::*;
pub use {apple_tv::*, authentication::*, bluetooth::*};
pub use {energy::*, esphome::*};
pub use {gdacs::*, ipp::*, lifx::*};
pub use {generic_camera::*, github::*, google_cast::*, google_translate::*};
pub use {unifi::*, upnp::*, usgs_earthquakes::*, wake_on_lan::*};

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub server: ServerConfig,
    pub auth: AuthConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub notifications: NotificationConfig,
    pub apple_tv: AppleTvConfig,
    pub household: HouseholdConfig,
    pub mqtt: MqttConfig,
    pub unifi: UnifiConfig,
    pub jellyfin: JellyfinConfig,
    pub weather: WeatherConfig,
    pub ping: PingConfig,
    pub psn: PsnConfig,
    pub wake_on_lan: WakeOnLanConfig,
    pub system_monitor: SystemMonitorConfig,
    pub generic_camera: GenericCameraConfig,
    pub google_cast: GoogleCastConfig,
    pub google_translate: GoogleTranslateConfig,
    pub rest: RestConfig,
    pub snmp: SnmpConfig,
    pub rpi_power: RpiPowerConfig,
    pub roku: RokuConfig,
    pub samsung_tv: SamsungTvConfig,
    pub nut: NutConfig,
    pub onvif: OnvifConfig,
    pub sonos: SonosConfig,
    pub moon: MoonConfig,
    pub local_sensors: LocalSensorConfig,
    pub services: ServiceMonitorConfig,
    pub gdacs: GdacsConfig,
    pub github: GithubConfig,
    pub smartthings: SmartThingsConfig,
    pub switchbot: SwitchBotConfig,
    pub tahoma: TahomaConfig,
    pub flo: FloConfig,
    pub doorbird: DoorBirdConfig,
    pub tuya: TuyaCloudConfig,
    pub smart_life: TuyaCloudConfig,
    pub tp_link: TpLinkConfig,
    pub reolink: ReolinkConfig,
    pub roborock: RoborockConfig,
    pub ring: RingConfig,
    pub nest: NestConfig,
    pub netatmo: NetatmoConfig,
    pub nuki: NukiConfig,
    pub august: YaleXsConfig,
    pub yale: YaleXsConfig,
    pub tfl: TflConfig,
    pub rail: RailConfig,
    pub usgs_earthquakes: UsgsEarthquakesConfig,
    pub shelly: ShellyConfig,
    pub tasmota: TasmotaConfig,
    pub esphome: EspHomeConfig,
    pub energy: EnergyConfig,
    pub wled: WledConfig,
    pub hue: HueConfig,
    pub wiz: WizConfig,
    pub lifx: LifxConfig,
    pub ipp: IppConfig,
    pub upnp: UpnpConfig,
    pub zigbee: ZigbeeConfig,
    pub matter: MatterConfig,
    pub thread: ThreadConfig,
    pub homekit: HomeKitConfig,
    pub zwave: ZWaveConfig,
    pub bluetooth: BluetoothConfig,
    pub bosch_shc: BoschShcConfig,
    pub adapters: AdapterConfig,
    pub devices: DeviceConfig,
    pub schedules: Vec<ScheduleConfig>,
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
pub struct JellyfinConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub poll_seconds: u64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct AdapterConfig {
    pub enabled: bool,
    pub tokens: Vec<String>,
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
        validation::validate(self, path)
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
    fn checked_in_example_configuration_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../haven.example.toml");
        Config::load_path(&path).expect("example configuration should stay valid");
    }
}
