use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct FloConfig {
    pub enabled: bool,
    pub username: String,
    pub password: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for FloConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            username: String::new(),
            password: String::new(),
            poll_seconds: 60,
            timeout_seconds: 20,
        }
    }
}

pub(super) fn validate(config: &FloConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: flo.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: flo.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for (name, value) in [
        ("username", &config.username),
        ("password", &config.password),
    ] {
        anyhow::ensure!(
            value.len() <= 4_096 && !value.chars().any(char::is_control),
            "{}: flo.{name} is invalid",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            !config.username.trim().is_empty() && !config.password.is_empty(),
            "{}: enabled Flo requires an account email and password",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_configuration_requires_account_credentials() {
        let mut config = FloConfig {
            enabled: true,
            username: "owner@example.com".into(),
            ..FloConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.password = "private".into();
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
