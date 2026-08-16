use std::{collections::HashSet, net::IpAddr, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct TpLinkConfig {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<TpLinkDeviceConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct TpLinkDeviceConfig {
    pub id: String,
    pub hardware_id: String,
    pub name: String,
    pub host: String,
    pub protocol: String,
    pub username: String,
    pub password: String,
}

impl Default for TpLinkConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_enabled: true,
            scan_seconds: 60,
            search_seconds: 3,
            poll_seconds: 10,
            timeout_seconds: 5,
            devices: vec![],
        }
    }
}

impl Default for TpLinkDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            hardware_id: String::new(),
            name: String::new(),
            host: String::new(),
            protocol: "legacy".into(),
            username: String::new(),
            password: String::new(),
        }
    }
}

pub(super) fn validate(config: &TpLinkConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=3_600).contains(&config.scan_seconds),
        "{}: tp_link.scan_seconds must be between 15 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=15).contains(&config.search_seconds),
        "{}: tp_link.search_seconds must be between 1 and 15",
        path.display()
    );
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: tp_link.poll_seconds must be between 5 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=30).contains(&config.timeout_seconds),
        "{}: tp_link.timeout_seconds must be between 1 and 30",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut hardware_ids = HashSet::new();
    anyhow::ensure!(
        config.devices.len() <= 256,
        "{}: tp_link.devices cannot contain more than 256 devices",
        path.display()
    );
    for device in &config.devices {
        anyhow::ensure!(
            valid_id(&device.id) && ids.insert(device.id.to_ascii_lowercase()),
            "{}: TP-Link device IDs must be unique safe identifiers",
            path.display()
        );
        anyhow::ensure!(
            device.hardware_id.is_empty()
                || (valid_hardware_id(&device.hardware_id)
                    && hardware_ids.insert(device.hardware_id.to_ascii_lowercase())),
            "{}: TP-Link hardware IDs must be unique safe identifiers",
            path.display()
        );
        anyhow::ensure!(
            !device.name.trim().is_empty() && device.name.len() <= 100,
            "{}: TP-Link device {} has an invalid name",
            path.display(),
            device.id
        );
        anyhow::ensure!(
            device.host.parse::<IpAddr>().is_ok() || valid_hostname(&device.host),
            "{}: TP-Link device {} has an invalid host",
            path.display(),
            device.id
        );
        anyhow::ensure!(
            matches!(device.protocol.as_str(), "legacy" | "klap" | "klap_v2"),
            "{}: TP-Link device {} has an unsupported protocol",
            path.display(),
            device.id
        );
        anyhow::ensure!(
            device.username.len() <= 320
                && device.password.len() <= 1_024
                && !device.username.chars().any(char::is_control)
                && !device.password.chars().any(char::is_control),
            "{}: TP-Link device {} has invalid credentials",
            path.display(),
            device.id
        );
    }
    Ok(())
}

fn valid_hardware_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 80 && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn valid_hostname(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 253
        && value.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_three_native_transport_generations() {
        for protocol in ["legacy", "klap", "klap_v2"] {
            let config = TpLinkConfig {
                devices: vec![TpLinkDeviceConfig {
                    id: format!("plug-{protocol}"),
                    name: "Desk plug".into(),
                    host: "192.0.2.10".into(),
                    protocol: protocol.into(),
                    ..TpLinkDeviceConfig::default()
                }],
                ..TpLinkConfig::default()
            };
            assert!(validate(&config, Path::new("test.toml")).is_ok());
        }
    }

    #[test]
    fn rejects_duplicate_or_noncanonical_hardware_identities() {
        let mut config = TpLinkConfig {
            devices: vec![
                TpLinkDeviceConfig {
                    id: "one".into(),
                    hardware_id: "aabbccdd".into(),
                    name: "One".into(),
                    host: "192.0.2.10".into(),
                    ..TpLinkDeviceConfig::default()
                },
                TpLinkDeviceConfig {
                    id: "two".into(),
                    hardware_id: "AABBCCDD".into(),
                    name: "Two".into(),
                    host: "192.0.2.11".into(),
                    ..TpLinkDeviceConfig::default()
                },
            ],
            ..TpLinkConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.devices[1].hardware_id = "aa:bb".into();
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
