use std::{collections::HashSet, net::IpAddr, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ReolinkConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub cameras: Vec<ReolinkHostConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ReolinkHostConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_tls: bool,
    pub username: String,
    pub password: String,
}

impl Default for ReolinkConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 10,
            timeout_seconds: 10,
            cameras: vec![],
        }
    }
}

impl Default for ReolinkHostConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: String::new(),
            port: 80,
            use_https: false,
            verify_tls: true,
            username: String::new(),
            password: String::new(),
        }
    }
}

pub(super) fn validate(config: &ReolinkConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: reolink.poll_seconds must be between 5 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=30).contains(&config.timeout_seconds),
        "{}: reolink.timeout_seconds must be between 1 and 30",
        path.display()
    );
    let mut ids = HashSet::new();
    for camera in &config.cameras {
        anyhow::ensure!(
            safe_id(&camera.id) && ids.insert(camera.id.to_ascii_lowercase()),
            "{}: Reolink host IDs must be unique safe identifiers",
            path.display()
        );
        anyhow::ensure!(
            !camera.name.trim().is_empty() && camera.name.len() <= 100,
            "{}: Reolink host {} has an invalid name",
            path.display(),
            camera.id
        );
        anyhow::ensure!(
            camera.host.parse::<IpAddr>().is_ok() || valid_hostname(&camera.host),
            "{}: Reolink host {} has an invalid address",
            path.display(),
            camera.id
        );
        anyhow::ensure!(
            camera.port > 0
                && !camera.username.trim().is_empty()
                && camera.username.len() <= 100
                && !camera.password.is_empty()
                && camera.password.len() <= 31
                && !camera.username.chars().any(char::is_control)
                && !camera.password.chars().any(char::is_control),
            "{}: Reolink host {} has invalid connection credentials",
            path.display(),
            camera.id
        );
    }
    Ok(())
}

fn safe_id(value: &str) -> bool {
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
    fn validates_a_private_camera_account() {
        let config = ReolinkConfig {
            cameras: vec![ReolinkHostConfig {
                id: "front".into(),
                name: "Front door".into(),
                host: "camera.local".into(),
                username: "haven".into(),
                password: "private".into(),
                ..ReolinkHostConfig::default()
            }],
            ..ReolinkConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
