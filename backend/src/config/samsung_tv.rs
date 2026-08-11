use crate::integrations::wake_on_lan::parse_mac;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, net::IpAddr, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SamsungTvConfig {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub timeout_seconds: u64,
    pub token_storage: String,
    pub devices: Vec<SamsungTvDeviceConfig>,
}

impl Default for SamsungTvConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_enabled: true,
            scan_seconds: 30,
            search_seconds: 3,
            timeout_seconds: 5,
            token_storage: "data/samsung-tv-tokens.json".into(),
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SamsungTvDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub mac: String,
}

pub(super) fn validate(config: &SamsungTvConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (1..=60).contains(&config.timeout_seconds)
            && config.search_seconds < config.scan_seconds
            && crate::integrations::samsung_tv::token_storage_path(&config.token_storage).is_ok(),
        "{}: Samsung TV timing or token-storage settings are invalid",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut hosts = HashSet::new();
    for device in &config.devices {
        anyhow::ensure!(
            safe_id(&device.id)
                && ids.insert(device.id.to_ascii_lowercase())
                && !device.name.trim().is_empty()
                && device.name.len() <= 100
                && safe_host(&device.host)
                && hosts.insert(device.host.to_ascii_lowercase())
                && matches!(device.port, 0 | 8001 | 8002)
                && (device.mac.is_empty() || parse_mac(&device.mac).is_some()),
            "{}: Samsung TV devices require a unique safe id, name, local host, optional port 8001/8002, and optional MAC address",
            path.display()
        );
    }
    Ok(())
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn safe_host(value: &str) -> bool {
    if let Ok(address) = value.parse::<IpAddr>() {
        return match address {
            IpAddr::V4(address) => address.is_private() || address.is_link_local(),
            IpAddr::V6(address) => address.is_unique_local() || address.is_unicast_link_local(),
        };
    }
    let lower = value.to_ascii_lowercase();
    lower.ends_with(".local")
        && lower.len() <= 253
        && lower
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_local_manual_tv_and_rejects_public_hosts() {
        let valid: Config = toml::from_str(
            r#"[samsung_tv]
enabled = true

[[samsung_tv.devices]]
id = "lounge-tv"
name = "Lounge TV"
host = "10.0.0.42"
mac = "00:11:22:aa:bb:cc""#,
        )
        .expect("config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let invalid: Config = toml::from_str(
            r#"[[samsung_tv.devices]]
id = "remote-tv"
name = "Remote TV"
host = "8.8.8.8""#,
        )
        .expect("shape");
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}
