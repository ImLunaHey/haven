use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct UsgsEarthquakesConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
}

impl Default for UsgsEarthquakesConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 60,
        }
    }
}

pub(super) fn validate(config: &UsgsEarthquakesConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (60..=86_400).contains(&config.poll_seconds),
        "{}: usgs_earthquakes.poll_seconds must be between 60 and 86400",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn feed_is_opt_in_and_polling_is_bounded() {
        let config = UsgsEarthquakesConfig::default();
        assert!(!config.enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());

        let mut invalid = Config::default();
        invalid.usgs_earthquakes.poll_seconds = 59;
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}
