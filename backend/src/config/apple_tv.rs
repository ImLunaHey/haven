use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppleTvConfig {
    pub enabled: bool,
    pub pairing_storage: String,
    pub scan_seconds: u64,
    pub search_seconds: u64,
}

impl Default for AppleTvConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            pairing_storage: "data/apple-tv-native.json".into(),
            scan_seconds: 30,
            search_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &AppleTvConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !config.pairing_storage.trim().is_empty(),
        "{}: Apple TV pairing storage path must not be empty",
        path.display()
    );
    anyhow::ensure!(
        (10..=86_400).contains(&config.scan_seconds)
            && (1..=30).contains(&config.search_seconds)
            && config.search_seconds < config.scan_seconds,
        "{}: Apple TV discovery timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_bounded_and_disabled() {
        let config = AppleTvConfig::default();
        assert!(!config.enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_an_empty_pairing_store() {
        let config = AppleTvConfig {
            pairing_storage: " ".into(),
            ..AppleTvConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
