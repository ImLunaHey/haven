use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ShellyConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<ShellyDeviceConfig>,
}

impl Default for ShellyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 15,
            timeout_seconds: 8,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ShellyDeviceConfig {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub password: String,
    pub verify_tls: bool,
}

pub(super) fn validate(config: &ShellyConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (2..=3_600).contains(&config.poll_seconds) && (1..=60).contains(&config.timeout_seconds),
        "{}: shelly poll_seconds must be 2..3600 and timeout_seconds must be 1..60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut urls = HashSet::new();
    for device in &config.devices {
        let parsed = Url::parse(&device.base_url);
        let valid_url = parsed.as_ref().is_ok_and(|url| {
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
                && device.password.len() <= 256,
            "{}: Shelly devices require a unique safe id, name and root HTTP(S) URL without embedded credentials",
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
    fn validates_distinct_root_device_urls() {
        let config: Config = toml::from_str(
            r#"[shelly]
enabled = true
poll_seconds = 5

[[shelly.devices]]
id = "kitchen-relay"
name = "Kitchen relay"
base_url = "http://10.0.0.42"
password = "secret"
verify_tls = true"#,
        )
        .expect("valid Shelly config shape");
        assert!(config.validate(Path::new("test.toml")).is_ok());

        let mut invalid = config;
        invalid.shelly.devices[0].base_url = "http://admin:secret@10.0.0.42/rpc".into();
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}
