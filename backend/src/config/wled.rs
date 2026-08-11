use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WledConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub reconnect_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<WledDeviceConfig>,
}

impl Default for WledConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            reconnect_seconds: 5,
            timeout_seconds: 8,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WledDeviceConfig {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub verify_tls: bool,
}

pub(super) fn validate(config: &WledConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (2..=3_600).contains(&config.poll_seconds)
            && (1..=300).contains(&config.reconnect_seconds)
            && (1..=60).contains(&config.timeout_seconds),
        "{}: WLED polling, reconnect and timeout values are out of range",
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
                && urls.insert(device.base_url.trim_end_matches('/').to_ascii_lowercase()),
            "{}: WLED devices require a unique safe id, name and root HTTP(S) URL",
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
    fn accepts_distinct_local_wled_controllers() {
        let config: Config = toml::from_str(
            r#"[wled]
enabled = true
[[wled.devices]]
id = "tv-backlight"
name = "TV backlight"
base_url = "http://wled-tv.local""#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }
}
