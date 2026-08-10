use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NutConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<NutDeviceConfig>,
}

impl Default for NutConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 5,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NutDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub ups: String,
    pub username: String,
    pub password: String,
}

impl Default for NutDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: "127.0.0.1".into(),
            port: 3493,
            ups: "ups".into(),
            username: String::new(),
            password: String::new(),
        }
    }
}

pub(super) fn validate(config: &NutConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds) && (1..=30).contains(&config.timeout_seconds),
        "{}: nut poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
        path.display()
    );
    let mut ids = HashSet::new();
    for device in &config.devices {
        anyhow::ensure!(
            safe_token(&device.id, 80)
                && ids.insert(device.id.to_ascii_lowercase())
                && !device.name.trim().is_empty()
                && device.name.len() <= 100
                && !device.host.trim().is_empty()
                && device.host.len() <= 253
                && !device.host.chars().any(char::is_whitespace)
                && device.port > 0
                && safe_token(&device.ups, 100)
                && device.username.len() <= 100
                && device.password.len() <= 4096
                && !device.username.contains(['\r', '\n'])
                && !device.password.contains(['\r', '\n'])
                && device.username.is_empty() == device.password.is_empty(),
            "{}: NUT devices require a unique safe id, name, host/port, UPS name and optional username/password pair",
            path.display()
        );
    }
    Ok(())
}

fn safe_token(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn devices_require_safe_protocol_tokens_and_auth_pairs() {
        let valid: Config = toml::from_str(
            r#"[nut]
enabled = true

[[nut.devices]]
id = "rack-ups"
name = "Rack UPS"
host = "10.0.0.50"
ups = "main"
username = "haven"
password = "secret""#,
        )
        .expect("valid NUT config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let injected: Config = toml::from_str(
            r#"[[nut.devices]]
id = "rack-ups"
name = "Rack UPS"
host = "10.0.0.50"
ups = "main\nLIST UPS""#,
        )
        .expect("valid TOML shape");
        assert!(injected.validate(Path::new("test.toml")).is_err());
    }
}
