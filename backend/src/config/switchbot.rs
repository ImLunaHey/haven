use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SwitchBotConfig {
    pub enabled: bool,
    pub token: String,
    pub secret: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for SwitchBotConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            secret: String::new(),
            poll_seconds: 60,
            timeout_seconds: 15,
        }
    }
}

pub(super) fn validate(config: &SwitchBotConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: switchbot.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: switchbot.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for (name, value) in [("token", &config.token), ("secret", &config.secret)] {
        anyhow::ensure!(
            value.len() <= 4_096 && !value.chars().any(char::is_control),
            "{}: switchbot.{name} is invalid",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            !config.token.trim().is_empty() && !config.secret.trim().is_empty(),
            "{}: enabled SwitchBot requires an account token and client secret",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_configuration_requires_both_credentials() {
        let mut config = SwitchBotConfig {
            enabled: true,
            ..SwitchBotConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.token = "token".into();
        config.secret = "secret".into();
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
