use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct PingConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub targets: Vec<PingTargetConfig>,
}

impl Default for PingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 2,
            targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct PingTargetConfig {
    pub address: String,
    pub name: String,
}

pub(super) fn validate(config: &PingConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds) && (1..=30).contains(&config.timeout_seconds),
        "{}: ping poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
        path.display()
    );
    let mut addresses = HashSet::new();
    for target in &config.targets {
        anyhow::ensure!(
            !target.address.trim().is_empty()
                && target.address.len() <= 253
                && !target.name.trim().is_empty()
                && target.name.len() <= 100
                && !target.address.chars().any(char::is_whitespace),
            "{}: ping targets require a hostname/address and name",
            path.display()
        );
        anyhow::ensure!(
            addresses.insert(target.address.to_ascii_lowercase()),
            "{}: ping target addresses must be unique",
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
    fn accepts_valid_targets() {
        let config: Config = toml::from_str(
            r#"[ping]
enabled = true
poll_seconds = 30
timeout_seconds = 2

[[ping.targets]]
address = "10.0.0.1"
name = "Gateway""#,
        )
        .expect("valid ping config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_case_insensitive_duplicate_addresses() {
        let duplicate: Config = toml::from_str(
            r#"[[ping.targets]]
address = "gateway.local"
name = "Gateway"

[[ping.targets]]
address = "GATEWAY.LOCAL"
name = "Duplicate""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }
}
