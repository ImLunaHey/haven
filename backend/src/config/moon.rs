use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MoonConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
}

impl Default for MoonConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 3_600,
        }
    }
}

pub(super) fn validate(config: &MoonConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (60..=86_400).contains(&config.poll_seconds),
        "{}: moon.poll_seconds must be between 60 and 86400",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn polling_is_bounded_for_hot_reload() {
        let mut config = Config::default();
        config.moon.enabled = true;
        config.moon.poll_seconds = 60;
        assert!(config.validate(Path::new("test.toml")).is_ok());
        config.moon.poll_seconds = 1;
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
