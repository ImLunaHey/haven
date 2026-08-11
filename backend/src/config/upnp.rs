use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct UpnpConfig {
    pub enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for UpnpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scan_seconds: 300,
            search_seconds: 3,
            timeout_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &UpnpConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (1..=30).contains(&config.timeout_seconds),
        "{}: UPnP scan, search and request timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conservative_defaults_bound_multicast_and_http_work() {
        let config = UpnpConfig::default();
        assert!(config.search_seconds < config.scan_seconds);
        assert!(!config.enabled);
    }
}
