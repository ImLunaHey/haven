use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RingConfig {
    pub enabled: bool,
    pub username: String,
    pub hardware_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for RingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            username: String::new(),
            hardware_id: String::new(),
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at: 0,
            poll_seconds: 30,
            timeout_seconds: 20,
        }
    }
}

impl RingConfig {
    pub fn connected(&self) -> bool {
        !self.username.is_empty()
            && !self.hardware_id.is_empty()
            && !self.access_token.is_empty()
            && !self.refresh_token.is_empty()
    }
}

pub(super) fn validate(config: &RingConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=3_600).contains(&config.poll_seconds),
        "{}: ring.poll_seconds must be between 15 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: ring.timeout_seconds must be between 1 and 60",
        path.display()
    );
    if config.enabled {
        anyhow::ensure!(
            config.connected(),
            "{}: enabled Ring requires a completed account login",
            path.display()
        );
    }
    for value in [
        &config.username,
        &config.hardware_id,
        &config.access_token,
        &config.refresh_token,
    ] {
        anyhow::ensure!(
            value.len() <= 4096 && !value.chars().any(char::is_control),
            "{}: Ring account data is invalid",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_account_requires_tokens() {
        let config = RingConfig {
            enabled: true,
            ..RingConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
