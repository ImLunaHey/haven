use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct LifxDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub target: String,
    pub relay_count: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct LifxIntegrationSettings {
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
    pub transition_ms: u32,
    pub devices: Vec<LifxDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct LifxDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub target: String,
    pub relay_count: Option<u8>,
}

pub(crate) struct Update {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub broadcast_address: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub transition_ms: u32,
    pub devices: Vec<LifxDeviceSettingsInput>,
}

pub(crate) fn apply(config: &mut config::LifxConfig, update: Update) {
    config.enabled = update.enabled;
    config.discovery_enabled = update.discovery_enabled;
    config.scan_seconds = update.scan_seconds;
    config.search_seconds = update.search_seconds;
    if let Ok(address) = update.broadcast_address.trim().parse() {
        config.broadcast_address = address;
    }
    config.poll_seconds = update.poll_seconds;
    config.timeout_seconds = update.timeout_seconds;
    config.transition_ms = update.transition_ms;
    config.devices = update
        .devices
        .into_iter()
        .map(|device| config::LifxDeviceConfig {
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            port: device.port,
            target: device.target.trim().to_ascii_lowercase(),
            relay_count: device.relay_count,
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_normalises_target_and_identity() {
        let mut config = config::LifxConfig::default();
        apply(
            &mut config,
            Update {
                enabled: true,
                discovery_enabled: true,
                scan_seconds: 60,
                search_seconds: 3,
                broadcast_address: "192.168.1.255".into(),
                poll_seconds: 5,
                timeout_seconds: 3,
                transition_ms: 300,
                devices: vec![LifxDeviceSettingsInput {
                    id: " lamp ".into(),
                    name: " Desk lamp ".into(),
                    host: " 10.0.0.61 ".into(),
                    port: 56_700,
                    target: " D0:73:D5:12:34:56 ".into(),
                    relay_count: Some(4),
                }],
            },
        );
        assert_eq!(config.devices[0].id, "lamp");
        assert_eq!(config.devices[0].target, "d0:73:d5:12:34:56");
        assert_eq!(config.devices[0].relay_count, Some(4));
        assert_eq!(config.broadcast_address.to_string(), "192.168.1.255");
    }
}
