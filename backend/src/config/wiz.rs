use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, net::IpAddr, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WizConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<WizDeviceConfig>,
}

impl Default for WizConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 5,
            timeout_seconds: 3,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WizDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

impl Default for WizDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: String::new(),
            port: 38_899,
        }
    }
}

pub(super) fn validate(config: &WizConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (2..=3_600).contains(&config.poll_seconds) && (1..=30).contains(&config.timeout_seconds),
        "{}: WiZ polling or timeout is out of range",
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
        anyhow::ensure!(
            safe_id
                && ids.insert(device.id.to_ascii_lowercase())
                && !device.name.trim().is_empty()
                && device.name.len() <= 100
                && device.host.parse::<IpAddr>().is_ok()
                && device.port > 0
                && endpoints.insert((device.host.clone(), device.port)),
            "{}: WiZ devices require a unique safe id, name and literal IP endpoint",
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
    fn requires_stable_literal_ip_addresses() {
        let config: Config = toml::from_str(
            r#"[wiz]
enabled = true
[[wiz.devices]]
id = "floor-lamp"
name = "Floor lamp"
host = "10.0.0.60""#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }
}
