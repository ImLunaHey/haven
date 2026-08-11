use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GoogleCastConfig {
    pub enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
}

impl Default for GoogleCastConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scan_seconds: 30,
            search_seconds: 3,
        }
    }
}

pub(super) fn validate(config: &GoogleCastConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && config.search_seconds < config.scan_seconds,
        "{}: Google Cast scan timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_local_bounded_and_disabled() {
        let config = GoogleCastConfig::default();
        assert!(!config.enabled);
        assert!(config.search_seconds < config.scan_seconds);
    }
}
