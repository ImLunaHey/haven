use std::{collections::HashSet, path::Path};

use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NukiConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub bridges: Vec<NukiBridgeConfig>,
}

impl Default for NukiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 10,
            bridges: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NukiBridgeConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub token: String,
    pub callback_url: String,
    pub callback_secret: String,
}

pub(super) fn validate(config: &NukiConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=3_600).contains(&config.poll_seconds),
        "{}: nuki.poll_seconds must be between 10 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: nuki.timeout_seconds must be between 1 and 60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut hosts = HashSet::new();
    for bridge in &config.bridges {
        validate_bridge(bridge, path)?;
        anyhow::ensure!(
            ids.insert(bridge.id.to_ascii_lowercase()),
            "{}: Nuki bridge ids must be unique",
            path.display()
        );
        anyhow::ensure!(
            hosts.insert(bridge.host.trim_end_matches('/').to_ascii_lowercase()),
            "{}: Nuki bridge origins must be unique",
            path.display()
        );
        if config.enabled {
            anyhow::ensure!(
                !bridge.name.trim().is_empty() && !bridge.token.is_empty(),
                "{}: enabled Nuki bridge {} requires a name and API token",
                path.display(),
                bridge.id
            );
        }
    }
    if config.enabled {
        anyhow::ensure!(
            !config.bridges.is_empty(),
            "{}: enabled Nuki requires at least one bridge",
            path.display()
        );
    }
    Ok(())
}

fn validate_bridge(bridge: &NukiBridgeConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !bridge.id.is_empty()
            && bridge.id.len() <= 64
            && bridge
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')),
        "{}: Nuki bridge ids must use 1-64 ASCII letters, digits, hyphens or underscores",
        path.display()
    );
    for (field, value) in [
        ("name", &bridge.name),
        ("token", &bridge.token),
        ("callback_url", &bridge.callback_url),
        ("callback_secret", &bridge.callback_secret),
    ] {
        anyhow::ensure!(
            value.len() <= 4_096 && !value.chars().any(char::is_control),
            "{}: Nuki bridge {} {field} is invalid",
            path.display(),
            bridge.id
        );
    }
    let host = Url::parse(bridge.host.trim())?;
    anyhow::ensure!(
        host.scheme() == "http"
            && host.host_str().is_some()
            && host.username().is_empty()
            && host.password().is_none()
            && host.path() == "/"
            && host.query().is_none()
            && host.fragment().is_none(),
        "{}: Nuki bridge {} host must be a credential-free HTTP origin",
        path.display(),
        bridge.id
    );
    if bridge.callback_url.is_empty() {
        anyhow::ensure!(
            bridge.callback_secret.is_empty(),
            "{}: Nuki bridge {} callback_secret requires callback_url",
            path.display(),
            bridge.id
        );
        return Ok(());
    }
    let callback = Url::parse(&bridge.callback_url)?;
    anyhow::ensure!(
        callback.scheme() == "http"
            && callback.host_str().is_some()
            && callback.query().is_none()
            && callback.fragment().is_none(),
        "{}: Nuki bridge {} callback must be an HTTP URL reachable from the bridge",
        path.display(),
        bridge.id
    );
    anyhow::ensure!(
        bridge.callback_secret.len() >= 24,
        "{}: Nuki bridge {} callback secret must contain at least 24 characters",
        path.display(),
        bridge.id
    );
    let expected = format!(
        "/api/integrations/nuki/callback/{}/{}",
        bridge.id, bridge.callback_secret
    );
    anyhow::ensure!(
        callback.path().ends_with(&expected),
        "{}: Nuki bridge {} callback URL must end with Haven's bridge id and secret path",
        path.display(),
        bridge.id
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bridge() -> NukiBridgeConfig {
        NukiBridgeConfig {
            id: "hall".into(),
            name: "Hall bridge".into(),
            host: "http://192.168.1.50:8080".into(),
            token: "private".into(),
            callback_url: "http://192.168.1.20:8080/api/integrations/nuki/callback/hall/0123456789abcdefghijklmn".into(),
            callback_secret: "0123456789abcdefghijklmn".into(),
        }
    }

    #[test]
    fn enabled_bridges_require_local_origins_and_credentials() {
        let config = NukiConfig {
            enabled: true,
            bridges: vec![bridge()],
            ..Default::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_ok());
        let mut unsafe_host = config.clone();
        unsafe_host.bridges[0].host = "http://token@192.168.1.50:8080".into();
        assert!(validate(&unsafe_host, Path::new("test.toml")).is_err());
    }

    #[test]
    fn callback_path_must_bind_bridge_and_secret() {
        let mut config = NukiConfig {
            bridges: vec![bridge()],
            ..Default::default()
        };
        config.bridges[0].callback_url =
            "http://192.168.1.20:8080/api/integrations/nuki/callback/other/0123456789abcdefghijklmn".into();
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
