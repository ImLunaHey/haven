use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SmartThingsConfig {
    pub enabled: bool,
    pub access_token: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for SmartThingsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            access_token: String::new(),
            poll_seconds: 60,
            timeout_seconds: 20,
        }
    }
}

pub(super) fn validate(config: &SmartThingsConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: smartthings.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: smartthings.timeout_seconds must be between 1 and 60",
        path.display()
    );
    anyhow::ensure!(
        config.access_token.len() <= 4_096 && !config.access_token.chars().any(char::is_control),
        "{}: smartthings.access_token is invalid",
        path.display()
    );
    if config.enabled {
        anyhow::ensure!(
            !config.access_token.trim().is_empty(),
            "{}: enabled SmartThings requires an access token",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_disabled_and_bounded() {
        let config = SmartThingsConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.poll_seconds, 60);
        assert_eq!(config.timeout_seconds, 20);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }

    #[test]
    fn enabled_configuration_requires_a_safe_token() {
        let mut config = SmartThingsConfig {
            enabled: true,
            ..SmartThingsConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.access_token = "private-access-token".into();
        assert!(validate(&config, Path::new("test.toml")).is_ok());
        config.access_token.push('\n');
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
