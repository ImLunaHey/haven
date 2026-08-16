use crate::integration_settings_apple_tv::AppleTvIntegrationSettings;
use crate::integration_settings_bosch_shc::{
    BoschShcControllerSettingsInput, BoschShcIntegrationSettings,
};
use crate::integration_settings_doorbird::{
    DoorBirdDeviceSettingsInput, DoorBirdIntegrationSettings,
};
use crate::integration_settings_flo::FloIntegrationSettings;
use crate::integration_settings_gdacs::GdacsIntegrationSettings;
use crate::integration_settings_github::GithubIntegrationSettings;
use crate::integration_settings_nest::NestIntegrationSettings;
use crate::integration_settings_netatmo::NetatmoIntegrationSettings;
use crate::integration_settings_nuki::{NukiBridgeSettingsInput, NukiIntegrationSettings};
use crate::integration_settings_rail::RailIntegrationSettings;
use crate::integration_settings_reolink::{ReolinkHostSettingsInput, ReolinkIntegrationSettings};
use crate::integration_settings_ring::RingIntegrationSettings;
use crate::integration_settings_roborock::RoborockIntegrationSettings;
use crate::integration_settings_samsung_tv::{
    SamsungTvDeviceSettingsInput, SamsungTvIntegrationSettings,
};
use crate::integration_settings_smartthings::SmartThingsIntegrationSettings;
use crate::integration_settings_snmp::{SnmpDeviceSettingsInput, SnmpIntegrationSettings};
use crate::integration_settings_switchbot::SwitchBotIntegrationSettings;
use crate::integration_settings_tahoma::TahomaIntegrationSettings;
use crate::integration_settings_tfl::TflIntegrationSettings;
use crate::integration_settings_tp_link::{TpLinkDeviceSettingsInput, TpLinkIntegrationSettings};
use crate::integration_settings_tuya_cloud::TuyaCloudIntegrationSettings;
use crate::integration_settings_usgs_earthquakes::UsgsEarthquakesIntegrationSettings;
use crate::integration_settings_yalexs::YaleXsIntegrationSettings;
use crate::{
    BluetoothIntegrationSettings, EspHomeDeviceSettingsInput, EspHomeIntegrationSettings,
    GoogleCastIntegrationSettings, HomeKitIntegrationSettings, HueBridgeSettingsInput,
    HueIntegrationSettings, IppIntegrationSettings, LifxDeviceSettingsInput,
    LifxIntegrationSettings, MatterIntegrationSettings, OnvifCameraSettingsInput,
    OnvifIntegrationSettings, RokuIntegrationSettings, RpiPowerIntegrationSettings,
    ShellyDeviceSettingsInput, ShellyIntegrationSettings, SonosIntegrationSettings,
    TasmotaDeviceSettingsInput, TasmotaIntegrationSettings, ThreadIntegrationSettings,
    UpnpIntegrationSettings, WizDeviceSettingsInput, WizIntegrationSettings,
    WledDeviceSettingsInput, WledIntegrationSettings, ZWaveIntegrationSettings,
    ZigbeeIntegrationSettings,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub(crate) mod psn;
pub(crate) use psn::PsnIntegrationSettings;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct IntegrationSettings {
    pub config_writable: bool,
    pub apple_tv: AppleTvIntegrationSettings,
    pub zigbee: ZigbeeIntegrationSettings,
    pub bluetooth: BluetoothIntegrationSettings,
    pub matter: MatterIntegrationSettings,
    pub thread: ThreadIntegrationSettings,
    pub homekit: HomeKitIntegrationSettings,
    pub zwave: ZWaveIntegrationSettings,
    pub shelly: ShellyIntegrationSettings,
    pub tasmota: TasmotaIntegrationSettings,
    pub esphome: EspHomeIntegrationSettings,
    pub wled: WledIntegrationSettings,
    pub hue: HueIntegrationSettings,
    pub wiz: WizIntegrationSettings,
    pub lifx: LifxIntegrationSettings,
    pub google_cast: GoogleCastIntegrationSettings,
    pub ipp: IppIntegrationSettings,
    pub rpi_power: RpiPowerIntegrationSettings,
    pub roku: RokuIntegrationSettings,
    pub psn: PsnIntegrationSettings,
    pub samsung_tv: SamsungTvIntegrationSettings,
    pub upnp: UpnpIntegrationSettings,
    pub onvif: OnvifIntegrationSettings,
    pub sonos: SonosIntegrationSettings,
    pub snmp: SnmpIntegrationSettings,
    pub gdacs: GdacsIntegrationSettings,
    pub github: GithubIntegrationSettings,
    pub smartthings: SmartThingsIntegrationSettings,
    pub switchbot: SwitchBotIntegrationSettings,
    pub tahoma: TahomaIntegrationSettings,
    pub flo: FloIntegrationSettings,
    pub doorbird: DoorBirdIntegrationSettings,
    pub tuya: TuyaCloudIntegrationSettings,
    pub smart_life: TuyaCloudIntegrationSettings,
    pub tp_link: TpLinkIntegrationSettings,
    pub reolink: ReolinkIntegrationSettings,
    pub roborock: RoborockIntegrationSettings,
    pub ring: RingIntegrationSettings,
    pub nest: NestIntegrationSettings,
    pub netatmo: NetatmoIntegrationSettings,
    pub nuki: NukiIntegrationSettings,
    pub bosch_shc: BoschShcIntegrationSettings,
    pub august: YaleXsIntegrationSettings,
    pub yale: YaleXsIntegrationSettings,
    pub tfl: TflIntegrationSettings,
    pub rail: RailIntegrationSettings,
    pub usgs_earthquakes: UsgsEarthquakesIntegrationSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(tag = "integration", rename_all = "snake_case")]
pub enum UpdateIntegrationSettingsInput {
    AppleTv {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
    },
    Zigbee {
        enabled: bool,
        transport: String,
        channel: u8,
    },
    Bluetooth {
        enabled: bool,
        adapter: String,
        active_scan: bool,
    },
    Matter {
        enabled: bool,
        #[ts(type = "number")]
        discovery_seconds: u64,
        allow_test_roots: bool,
        paa_roots: Option<String>,
        cd_roots: Option<String>,
        thread_dataset_hex: Option<String>,
        wifi_ssid: Option<String>,
        wifi_password: Option<String>,
    },
    Thread {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
    },
    Homekit {
        enabled: bool,
        pairing_storage: String,
    },
    Zwave {
        enabled: bool,
        serial_port: String,
        driver_script: String,
        cache_dir: String,
    },
    Shelly {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<ShellyDeviceSettingsInput>,
    },
    Tasmota {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<TasmotaDeviceSettingsInput>,
    },
    Esphome {
        enabled: bool,
        #[ts(type = "number")]
        reconnect_seconds: u64,
        #[ts(type = "number")]
        connect_timeout_seconds: u64,
        devices: Vec<EspHomeDeviceSettingsInput>,
    },
    Wled {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        reconnect_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<WledDeviceSettingsInput>,
    },
    Hue {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        reconnect_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        bridges: Vec<HueBridgeSettingsInput>,
    },
    Wiz {
        enabled: bool,
        discovery_enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        broadcast_address: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<WizDeviceSettingsInput>,
    },
    Lifx {
        enabled: bool,
        discovery_enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        broadcast_address: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        transition_ms: u32,
        devices: Vec<LifxDeviceSettingsInput>,
    },
    GoogleCast {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
    },
    Ipp {
        enabled: bool,
        #[ts(type = "number")]
        discovery_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        verify_tls: bool,
    },
    RpiPower {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
    },
    Roku {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Psn {
        enabled: bool,
        npsso: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    SamsungTv {
        enabled: bool,
        discovery_enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        token_storage: String,
        devices: Vec<SamsungTvDeviceSettingsInput>,
    },
    Upnp {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Onvif {
        enabled: bool,
        discovery_enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        event_pull_seconds: u64,
        #[ts(type = "number")]
        subscription_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        ffmpeg_path: String,
        cameras: Vec<OnvifCameraSettingsInput>,
    },
    Sonos {
        enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Snmp {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<SnmpDeviceSettingsInput>,
    },
    Gdacs {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        minimum_alert_level: String,
    },
    Github {
        enabled: bool,
        owner: String,
        repository: String,
        token: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
    },
    Smartthings {
        enabled: bool,
        access_token: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Switchbot {
        enabled: bool,
        token: Option<String>,
        secret: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Tahoma {
        enabled: bool,
        host: String,
        token: Option<String>,
        verify_tls: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Flo {
        enabled: bool,
        username: String,
        password: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    Doorbird {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<DoorBirdDeviceSettingsInput>,
    },
    Tuya {
        enabled: bool,
        region: String,
        access_id: String,
        access_secret: Option<String>,
        user_id: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    SmartLife {
        enabled: bool,
        region: String,
        access_id: String,
        access_secret: Option<String>,
        user_id: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
    },
    TpLink {
        enabled: bool,
        discovery_enabled: bool,
        #[ts(type = "number")]
        scan_seconds: u64,
        #[ts(type = "number")]
        search_seconds: u64,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        devices: Vec<TpLinkDeviceSettingsInput>,
    },
    Reolink {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        cameras: Vec<ReolinkHostSettingsInput>,
    },
    Roborock {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Ring {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Nest {
        enabled: bool,
        project_id: String,
        client_id: String,
        client_secret: Option<String>,
        redirect_uri: String,
        subscription_name: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        event_poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Netatmo {
        enabled: bool,
        client_id: String,
        client_secret: Option<String>,
        redirect_uri: String,
        scopes: String,
        webhook_url: String,
        webhook_secret: Option<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        event_poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Nuki {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        bridges: Vec<NukiBridgeSettingsInput>,
    },
    BoschShc {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        #[ts(type = "number")]
        long_poll_seconds: u64,
        controllers: Vec<BoschShcControllerSettingsInput>,
    },
    August {
        enabled: bool,
        client_id: String,
        client_secret: Option<String>,
        redirect_uri: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Yale {
        enabled: bool,
        client_id: String,
        client_secret: Option<String>,
        redirect_uri: String,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        timeout_seconds: u64,
        disconnect: bool,
    },
    Tfl {
        enabled: bool,
        app_key: Option<String>,
        line_ids: Vec<String>,
        #[ts(type = "number")]
        poll_seconds: u64,
    },
    Rail {
        eurostar_enabled: bool,
        sncf_enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
        #[ts(type = "number")]
        static_refresh_hours: u64,
    },
    UsgsEarthquakes {
        enabled: bool,
        #[ts(type = "number")]
        poll_seconds: u64,
    },
}
