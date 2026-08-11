use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SamsungTvDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub mac: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SamsungTvIntegrationSettings {
    pub enabled: bool,
    pub discovery_enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub token_storage: String,
    pub devices: Vec<SamsungTvDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SamsungTvDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub mac: String,
}

pub(crate) fn snapshot(config: &config::SamsungTvConfig) -> SamsungTvIntegrationSettings {
    SamsungTvIntegrationSettings {
        enabled: config.enabled,
        discovery_enabled: config.discovery_enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
        token_storage: config.token_storage.clone(),
        devices: config
            .devices
            .iter()
            .map(|device| SamsungTvDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                port: device.port,
                mac: device.mac.clone(),
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut config::SamsungTvConfig,
    enabled: bool,
    discovery_enabled: bool,
    scan_seconds: u64,
    search_seconds: u64,
    timeout_seconds: u64,
    token_storage: String,
    devices: Vec<SamsungTvDeviceSettingsInput>,
) {
    config.enabled = enabled;
    config.discovery_enabled = discovery_enabled;
    config.scan_seconds = scan_seconds;
    config.search_seconds = search_seconds;
    config.timeout_seconds = timeout_seconds;
    config.token_storage = token_storage.trim().into();
    config.devices = devices
        .into_iter()
        .map(|device| config::SamsungTvDeviceConfig {
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            port: device.port,
            mac: device.mac.trim().into(),
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_every_hot_reloadable_setting() {
        let mut config = config::SamsungTvConfig::default();
        apply(
            &mut config,
            true,
            false,
            60,
            4,
            8,
            " private/tokens.json ".into(),
            vec![SamsungTvDeviceSettingsInput {
                id: " lounge ".into(),
                name: " Lounge TV ".into(),
                host: " 10.0.0.42 ".into(),
                port: 8002,
                mac: " 00:11:22:aa:bb:cc ".into(),
            }],
        );
        assert!(config.enabled);
        assert!(!config.discovery_enabled);
        assert_eq!(config.token_storage, "private/tokens.json");
        assert_eq!(config.devices[0].name, "Lounge TV");
    }
}
