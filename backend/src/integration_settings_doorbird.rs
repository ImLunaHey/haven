use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DoorBirdIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<DoorBirdDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DoorBirdDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub username: String,
    pub password_configured: bool,
    pub verify_tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DoorBirdDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub username: String,
    pub password: Option<String>,
    pub verify_tls: bool,
}

pub(crate) fn snapshot(config: &config::DoorBirdConfig) -> DoorBirdIntegrationSettings {
    DoorBirdIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| DoorBirdDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                username: device.username.clone(),
                password_configured: !device.password.is_empty(),
                verify_tls: device.verify_tls,
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut config::DoorBirdConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<DoorBirdDeviceSettingsInput>,
) {
    let existing = config
        .devices
        .iter()
        .map(|device| (device.id.to_ascii_lowercase(), device.password.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| config::DoorBirdDeviceConfig {
            password: device.password.unwrap_or_else(|| {
                existing
                    .get(&device.id.to_ascii_lowercase())
                    .cloned()
                    .unwrap_or_default()
            }),
            id: device.id.trim().to_owned(),
            name: device.name.trim().to_owned(),
            host: device.host.trim().trim_end_matches('/').to_owned(),
            username: device.username.trim().to_owned(),
            verify_tls: device.verify_tls,
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_redact_and_omitted_device_passwords_are_preserved() {
        let mut config = config::DoorBirdConfig {
            devices: vec![config::DoorBirdDeviceConfig {
                id: "front".into(),
                name: "Front".into(),
                host: "http://doorbird.local".into(),
                username: "haven".into(),
                password: "private".into(),
                verify_tls: false,
            }],
            ..config::DoorBirdConfig::default()
        };
        apply(
            &mut config,
            true,
            30,
            10,
            vec![DoorBirdDeviceSettingsInput {
                id: "front".into(),
                name: "Front door".into(),
                host: "http://doorbird.local/".into(),
                username: "haven".into(),
                password: None,
                verify_tls: false,
            }],
        );
        assert_eq!(config.devices[0].password, "private");
        assert!(snapshot(&config).devices[0].password_configured);
    }
}
