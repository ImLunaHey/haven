use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HueConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub reconnect_seconds: u64,
    pub timeout_seconds: u64,
    pub bridges: Vec<HueBridgeConfig>,
}

impl Default for HueConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 60,
            reconnect_seconds: 5,
            timeout_seconds: 10,
            bridges: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HueBridgeConfig {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub app_key: String,
    pub client_key: String,
    pub verify_tls: bool,
}

pub(super) fn validate(config: &HueConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds)
            && (1..=300).contains(&config.reconnect_seconds)
            && (1..=60).contains(&config.timeout_seconds),
        "{}: Hue polling, reconnect and timeout values are out of range",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut urls = HashSet::new();
    for bridge in &config.bridges {
        let valid_url = Url::parse(&bridge.base_url).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && (url.path().is_empty() || url.path() == "/")
                && url.query().is_none()
                && url.fragment().is_none()
        });
        let safe_id = !bridge.id.is_empty()
            && bridge.id.len() <= 80
            && bridge.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        anyhow::ensure!(
            safe_id
                && ids.insert(bridge.id.to_ascii_lowercase())
                && !bridge.name.trim().is_empty()
                && bridge.name.len() <= 100
                && valid_url
                && urls.insert(bridge.base_url.trim_end_matches('/').to_ascii_lowercase())
                && bridge.app_key.len() <= 256
                && bridge.client_key.len() <= 256,
            "{}: Hue bridges require a unique safe id, name and root HTTP(S) URL",
            path.display()
        );
        anyhow::ensure!(
            !config.enabled || !bridge.app_key.is_empty(),
            "{}: enabled Hue bridges require an application key",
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
    fn enabled_bridges_require_application_keys() {
        let config: Config = toml::from_str(
            r#"[hue]
enabled = true
[[hue.bridges]]
id = "home"
name = "Home bridge"
base_url = "https://10.0.0.30""#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
