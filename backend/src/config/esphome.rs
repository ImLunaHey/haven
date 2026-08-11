use anyhow::Result;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct EspHomeConfig {
    pub enabled: bool,
    pub reconnect_seconds: u64,
    pub connect_timeout_seconds: u64,
    pub devices: Vec<EspHomeDeviceConfig>,
}

impl Default for EspHomeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            reconnect_seconds: 5,
            connect_timeout_seconds: 10,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct EspHomeDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub encryption_key: String,
}

impl Default for EspHomeDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: String::new(),
            port: 6053,
            encryption_key: String::new(),
        }
    }
}

pub(super) fn validate(config: &EspHomeConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (1..=300).contains(&config.reconnect_seconds)
            && (1..=60).contains(&config.connect_timeout_seconds),
        "{}: ESPHome reconnect_seconds must be 1..300 and connect_timeout_seconds must be 1..60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut endpoints = HashSet::new();
    for device in &config.devices {
        let safe_id = !device.id.is_empty()
            && device.id.len() <= 80
            && device.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        let safe_host = !device.host.trim().is_empty()
            && device.host.len() <= 253
            && !device.host.chars().any(char::is_whitespace);
        let valid_key = device.encryption_key.is_empty()
            || STANDARD
                .decode(&device.encryption_key)
                .is_ok_and(|key| key.len() == 32);
        anyhow::ensure!(
            safe_id
                && ids.insert(device.id.to_ascii_lowercase())
                && !device.name.trim().is_empty()
                && device.name.len() <= 100
                && safe_host
                && device.port > 0
                && endpoints.insert((device.host.to_ascii_lowercase(), device.port))
                && valid_key,
            "{}: ESPHome devices require a unique safe id, name, host/port and an optional 32-byte base64 encryption key",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_encrypted_native_api_devices() {
        let config: Config = toml::from_str(
            r#"[esphome]
enabled = true
[[esphome.devices]]
id = "laundry-air"
name = "Laundry air"
host = "laundry-air.local"
encryption_key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=""#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_keys_that_are_not_noise_psks() {
        let mut config = EspHomeConfig::default();
        config.devices.push(EspHomeDeviceConfig {
            id: "node".into(),
            name: "Node".into(),
            host: "node.local".into(),
            encryption_key: "not-a-key".into(),
            ..EspHomeDeviceConfig::default()
        });
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
