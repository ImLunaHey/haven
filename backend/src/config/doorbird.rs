use std::{collections::HashSet, path::Path};

use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct DoorBirdConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<DoorBirdDeviceConfig>,
}

impl Default for DoorBirdConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 10,
            devices: vec![],
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct DoorBirdDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub username: String,
    pub password: String,
    pub verify_tls: bool,
}

pub(super) fn validate(config: &DoorBirdConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=3_600).contains(&config.poll_seconds),
        "{}: doorbird.poll_seconds must be between 10 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: doorbird.timeout_seconds must be between 1 and 60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut hosts = HashSet::new();
    for device in &config.devices {
        anyhow::ensure!(
            !device.id.is_empty()
                && device.id.len() <= 64
                && device
                    .id
                    .chars()
                    .all(|value| value.is_ascii_alphanumeric() || matches!(value, '-' | '_')),
            "{}: DoorBird device ids must use 1-64 ASCII letters, digits, hyphens or underscores",
            path.display()
        );
        anyhow::ensure!(
            ids.insert(device.id.to_ascii_lowercase()),
            "{}: DoorBird device ids must be unique",
            path.display()
        );
        let host = Url::parse(device.host.trim()).map_err(|error| {
            anyhow::anyhow!(
                "{}: DoorBird {} host is invalid: {error}",
                path.display(),
                device.id
            )
        })?;
        anyhow::ensure!(
            matches!(host.scheme(), "http" | "https")
                && host.host_str().is_some()
                && host.username().is_empty()
                && host.password().is_none()
                && host.query().is_none()
                && host.fragment().is_none(),
            "{}: DoorBird {} host must be a credential-free HTTP(S) device origin",
            path.display(),
            device.id
        );
        anyhow::ensure!(
            hosts.insert(
                device
                    .host
                    .trim()
                    .trim_end_matches('/')
                    .to_ascii_lowercase()
            ),
            "{}: DoorBird device hosts must be unique",
            path.display()
        );
        for (name, value) in [
            ("name", &device.name),
            ("username", &device.username),
            ("password", &device.password),
        ] {
            anyhow::ensure!(
                value.len() <= 4_096 && !value.chars().any(char::is_control),
                "{}: DoorBird {} {name} is invalid",
                path.display(),
                device.id
            );
        }
        if config.enabled {
            anyhow::ensure!(
                !device.name.trim().is_empty()
                    && !device.username.trim().is_empty()
                    && !device.password.is_empty(),
                "{}: enabled DoorBird {} requires a name, device user and password",
                path.display(),
                device.id
            );
        }
    }
    if config.enabled {
        anyhow::ensure!(
            !config.devices.is_empty(),
            "{}: enabled DoorBird requires at least one device",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enabled_devices_require_safe_unique_origins_and_credentials() {
        let mut config = DoorBirdConfig {
            enabled: true,
            devices: vec![DoorBirdDeviceConfig {
                id: "front-door".into(),
                name: "Front door".into(),
                host: "http://doorbird.local".into(),
                username: "haven".into(),
                password: "private".into(),
                verify_tls: false,
            }],
            ..DoorBirdConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_ok());
        config.devices[0].host = "http://user:pass@doorbird.local".into();
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
