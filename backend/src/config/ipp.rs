use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct IppConfig {
    pub enabled: bool,
    pub discovery_seconds: u64,
    pub search_seconds: u64,
    pub timeout_seconds: u64,
    pub verify_tls: bool,
}

impl Default for IppConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_seconds: 300,
            search_seconds: 4,
            timeout_seconds: 8,
            verify_tls: false,
        }
    }
}

pub(super) fn validate(config: &IppConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=86_400).contains(&config.discovery_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (1..=30).contains(&config.timeout_seconds),
        "{}: IPP discovery, search, and request timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_bounded_and_accept_local_printer_certificates() {
        let config = IppConfig::default();
        assert!(!config.enabled);
        assert!(!config.verify_tls);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
