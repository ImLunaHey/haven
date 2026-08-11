use crate::{
    GoogleCastIntegrationSettings, IppIntegrationSettings, LifxDeviceSettingsInput,
    LifxIntegrationSettings, OnvifCameraSettingsInput, OnvifIntegrationSettings,
    RokuIntegrationSettings, RpiPowerIntegrationSettings, SonosIntegrationSettings,
    UpnpIntegrationSettings,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZigbeeIntegrationSettings {
    pub enabled: bool,
    pub transport: String,
    pub channel: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BluetoothIntegrationSettings {
    pub enabled: bool,
    pub adapter: String,
    pub active_scan: bool,
    pub encrypted_device_count: usize,
    pub gatt_device_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterIntegrationSettings {
    pub enabled: bool,
    pub production_attestation: bool,
    pub allow_test_roots: bool,
    pub paa_roots: String,
    pub cd_roots: String,
    pub paa_roots_configured: bool,
    pub cd_roots_configured: bool,
    pub thread_credentials_configured: bool,
    pub wifi_credentials_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HomeKitIntegrationSettings {
    pub enabled: bool,
    pub pairing_storage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZWaveIntegrationSettings {
    pub enabled: bool,
    pub serial_port: String,
    pub driver_script: String,
    pub cache_dir: String,
    pub security_keys_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ShellyDeviceSettings {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub password_configured: bool,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ShellyIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<ShellyDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ShellyDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub password: Option<String>,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TasmotaDeviceSettings {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub username: String,
    pub password_configured: bool,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TasmotaIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<TasmotaDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TasmotaDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub username: String,
    pub password: Option<String>,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct EspHomeDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub encryption_key_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct EspHomeIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub reconnect_seconds: u64,
    #[ts(type = "number")]
    pub connect_timeout_seconds: u64,
    pub devices: Vec<EspHomeDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct EspHomeDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub encryption_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WledDeviceSettings {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WledIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub reconnect_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<WledDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WledDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueBridgeSettings {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub app_key_configured: bool,
    pub client_key_configured: bool,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub reconnect_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub bridges: Vec<HueBridgeSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueBridgeSettingsInput {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub app_key: Option<String>,
    pub client_key: Option<String>,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueRegistrationInput {
    pub base_url: String,
    pub verify_tls: bool,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueRegistrationResult {
    pub app_key: String,
    pub client_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HueBridgeCandidate {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WizDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WizIntegrationSettings {
    pub enabled: bool,
    pub discovery_enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    pub broadcast_address: String,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<WizDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct WizDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct IntegrationSettings {
    pub config_writable: bool,
    pub zigbee: ZigbeeIntegrationSettings,
    pub bluetooth: BluetoothIntegrationSettings,
    pub matter: MatterIntegrationSettings,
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
    pub upnp: UpnpIntegrationSettings,
    pub onvif: OnvifIntegrationSettings,
    pub sonos: SonosIntegrationSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "integration", rename_all = "snake_case")]
pub enum UpdateIntegrationSettingsInput {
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
        allow_test_roots: bool,
        paa_roots: Option<String>,
        cd_roots: Option<String>,
        thread_dataset_hex: Option<String>,
        wifi_ssid: Option<String>,
        wifi_password: Option<String>,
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
}
