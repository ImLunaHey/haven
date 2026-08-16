use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TpLinkDeviceSettings {
    pub id: String,
    pub hardware_id: Option<String>,
    pub name: String,
    pub host: String,
    pub protocol: String,
    pub username: String,
    pub password_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TpLinkDeviceSettingsInput {
    pub id: String,
    pub hardware_id: Option<String>,
    pub name: String,
    pub host: String,
    pub protocol: String,
    pub username: String,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TpLinkIntegrationSettings {
    pub enabled: bool,
    pub discovery_enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<TpLinkDeviceSettings>,
}

pub(crate) struct Update {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<TpLinkDeviceSettingsInput>,
}

pub(crate) fn snapshot(config: &config::TpLinkConfig) -> TpLinkIntegrationSettings {
    TpLinkIntegrationSettings {
        enabled: config.enabled,
        discovery_enabled: config.discovery_enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| TpLinkDeviceSettings {
                id: device.id.clone(),
                hardware_id: (!device.hardware_id.is_empty()).then(|| device.hardware_id.clone()),
                name: device.name.clone(),
                host: device.host.clone(),
                protocol: device.protocol.clone(),
                username: device.username.clone(),
                password_configured: !device.password.is_empty(),
            })
            .collect(),
    }
}

pub(crate) fn apply(config: &mut config::TpLinkConfig, update: Update) {
    let passwords = config
        .devices
        .iter()
        .map(|device| (device.id.clone(), device.password.clone()))
        .collect::<HashMap<_, _>>();
    let hardware_ids = config
        .devices
        .iter()
        .map(|device| (device.id.clone(), device.hardware_id.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = update.enabled;
    config.discovery_enabled = update.discovery_enabled;
    config.scan_seconds = update.scan_seconds;
    config.search_seconds = update.search_seconds;
    config.poll_seconds = update.poll_seconds;
    config.timeout_seconds = update.timeout_seconds;
    config.devices = update
        .devices
        .into_iter()
        .map(|device| config::TpLinkDeviceConfig {
            password: device
                .password
                .unwrap_or_else(|| passwords.get(device.id.trim()).cloned().unwrap_or_default()),
            id: device.id.trim().into(),
            hardware_id: device
                .hardware_id
                .unwrap_or_else(|| {
                    hardware_ids
                        .get(device.id.trim())
                        .cloned()
                        .unwrap_or_default()
                })
                .trim()
                .to_ascii_lowercase(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            protocol: device.protocol.trim().into(),
            username: device.username.trim().into(),
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_redacts_and_update_preserves_passwords() {
        let mut config = config::TpLinkConfig {
            devices: vec![config::TpLinkDeviceConfig {
                id: "desk".into(),
                hardware_id: "aabbccdd".into(),
                name: "Desk".into(),
                host: "192.0.2.10".into(),
                protocol: "klap".into(),
                username: "owner@example.test".into(),
                password: "private".into(),
            }],
            ..config::TpLinkConfig::default()
        };
        let settings = snapshot(&config);
        assert!(settings.devices[0].password_configured);

        apply(
            &mut config,
            Update {
                enabled: true,
                discovery_enabled: false,
                scan_seconds: 90,
                search_seconds: 4,
                poll_seconds: 12,
                timeout_seconds: 6,
                devices: vec![TpLinkDeviceSettingsInput {
                    id: " desk ".into(),
                    hardware_id: None,
                    name: " Desk plug ".into(),
                    host: " 192.0.2.11 ".into(),
                    protocol: " klap_v2 ".into(),
                    username: " owner@example.test ".into(),
                    password: None,
                }],
            },
        );
        assert_eq!(config.devices[0].password, "private");
        assert_eq!(config.devices[0].host, "192.0.2.11");
        assert_eq!(config.devices[0].hardware_id, "aabbccdd");
        assert_eq!(config.devices[0].protocol, "klap_v2");
    }
}
