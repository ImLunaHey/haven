use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TasmotaConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<TasmotaDeviceConfig>,
}

impl Default for TasmotaConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 10,
            timeout_seconds: 8,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TasmotaDeviceConfig {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub username: String,
    pub password: String,
    pub verify_tls: bool,
}

pub(super) fn validate(config: &TasmotaConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (2..=3_600).contains(&config.poll_seconds) && (1..=60).contains(&config.timeout_seconds),
        "{}: tasmota poll_seconds must be 2..3600 and timeout_seconds must be 1..60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut urls = HashSet::new();
    for device in &config.devices {
        let valid_url = Url::parse(&device.base_url).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && (url.path().is_empty() || url.path() == "/")
                && url.query().is_none()
                && url.fragment().is_none()
        });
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
                && valid_url
                && urls.insert(device.base_url.trim_end_matches('/').to_ascii_lowercase())
                && device.username.len() <= 64
                && device.password.len() <= 256,
            "{}: Tasmota devices require a unique safe id, name and root HTTP(S) URL without embedded credentials",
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
    fn validates_local_tasmota_targets() {
        let config: Config = toml::from_str(
            r#"[tasmota]
enabled = true
[[tasmota.devices]]
id = "laundry-plug"
name = "Laundry plug"
base_url = "http://10.0.0.50"
username = "admin"
password = "secret""#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }
}
