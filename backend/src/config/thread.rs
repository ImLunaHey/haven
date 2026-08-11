use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThreadConfig {
    pub enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
}

impl Default for ThreadConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            scan_seconds: 60,
            search_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &ThreadConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=3_600).contains(&config.scan_seconds),
        "{}: thread.scan_seconds must be between 10 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=30).contains(&config.search_seconds),
        "{}: thread.search_seconds must be between 1 and 30",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn discovery_windows_are_bounded() {
        let valid: Config =
            toml::from_str("[thread]\nenabled = true\nscan_seconds = 30\nsearch_seconds = 3")
                .expect("valid Thread config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let invalid: Config =
            toml::from_str("[thread]\nsearch_seconds = 31").expect("valid TOML shape");
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}
