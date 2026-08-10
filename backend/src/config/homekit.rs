use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HomeKitConfig {
    pub enabled: bool,
    pub pairing_storage: String,
    pub discovery_seconds: u64,
}

impl Default for HomeKitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            pairing_storage: "data/homekit/controller.json".into(),
            discovery_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &HomeKitConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !config.pairing_storage.trim().is_empty() && (1..=30).contains(&config.discovery_seconds),
        "{}: HomeKit requires pairing storage and a discovery window between 1 and 30 seconds",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn requires_pairing_storage_and_bounded_discovery_window() {
        let valid: Config = toml::from_str(
            "[homekit]\nenabled = true\npairing_storage = 'data/pairings.json'\ndiscovery_seconds = 30",
        )
        .expect("valid HomeKit config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let missing_storage: Config =
            toml::from_str("[homekit]\npairing_storage = ''").expect("valid TOML shape");
        assert!(missing_storage.validate(Path::new("test.toml")).is_err());

        let excessive_discovery: Config =
            toml::from_str("[homekit]\ndiscovery_seconds = 31").expect("valid TOML shape");
        assert!(
            excessive_discovery
                .validate(Path::new("test.toml"))
                .is_err()
        );
    }
}
