use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RokuConfig {
    pub enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for RokuConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scan_seconds: 30,
            search_seconds: 3,
            timeout_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &RokuConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (1..=30).contains(&config.timeout_seconds)
            && config.search_seconds < config.scan_seconds,
        "{}: Roku discovery timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_local_bounded_and_disabled() {
        let config = RokuConfig::default();
        assert!(!config.enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
