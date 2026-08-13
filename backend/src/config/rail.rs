use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RailConfig {
    pub eurostar_enabled: bool,
    pub sncf_enabled: bool,
    pub poll_seconds: u64,
    pub static_refresh_hours: u64,
}

impl Default for RailConfig {
    fn default() -> Self {
        Self {
            eurostar_enabled: false,
            sncf_enabled: false,
            poll_seconds: 30,
            static_refresh_hours: 12,
        }
    }
}

pub(super) fn validate(config: &RailConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=300).contains(&config.poll_seconds),
        "{}: rail.poll_seconds must be between 15 and 300",
        path.display()
    );
    anyhow::ensure!(
        (1..=168).contains(&config.static_refresh_hours),
        "{}: rail.static_refresh_hours must be between 1 and 168",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe_and_bounded() {
        let config = RailConfig::default();
        assert!(!config.eurostar_enabled);
        assert!(!config.sncf_enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
