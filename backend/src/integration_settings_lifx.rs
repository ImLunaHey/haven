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
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct LifxIntegrationSettings {
    pub enabled: bool,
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
}

pub(crate) fn apply(
    config: &mut config::LifxConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    transition_ms: u32,
    devices: Vec<LifxDeviceSettingsInput>,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.transition_ms = transition_ms;
    config.devices = devices
        .into_iter()
        .map(|device| config::LifxDeviceConfig {
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            port: device.port,
            target: device.target.trim().to_ascii_lowercase(),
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
            true,
            5,
            3,
            300,
            vec![LifxDeviceSettingsInput {
                id: " lamp ".into(),
                name: " Desk lamp ".into(),
                host: " 10.0.0.61 ".into(),
                port: 56_700,
                target: " D0:73:D5:12:34:56 ".into(),
            }],
        );
        assert_eq!(config.devices[0].id, "lamp");
        assert_eq!(config.devices[0].target, "d0:73:d5:12:34:56");
    }
}
