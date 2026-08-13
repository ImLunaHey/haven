use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct PsnConfig {
    pub enabled: bool,
    pub npsso: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for PsnConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            npsso: String::new(),
            poll_seconds: 60,
            timeout_seconds: 15,
        }
    }
}

pub(super) fn validate(config: &PsnConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: psn.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (5..=60).contains(&config.timeout_seconds),
        "{}: psn.timeout_seconds must be between 5 and 60",
        path.display()
    );
    if config.enabled {
        let credential = config.npsso.trim();
        anyhow::ensure!(
            (16..=512).contains(&credential.len()) && !credential.chars().any(char::is_control),
            "{}: enabled PSN requires a valid NPSSO credential",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_disabled_and_rate_limited() {
        let config = PsnConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.poll_seconds, 60);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }

    #[test]
    fn enabled_integration_requires_a_private_credential() {
        let config = PsnConfig {
            enabled: true,
            npsso: "short".into(),
            ..PsnConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
