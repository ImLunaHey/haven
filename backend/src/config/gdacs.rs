use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct GdacsConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub minimum_alert_level: String,
}

impl Default for GdacsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 360,
            minimum_alert_level: "orange".into(),
        }
    }
}

pub(super) fn validate(config: &GdacsConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (360..=86_400).contains(&config.poll_seconds),
        "{}: gdacs.poll_seconds must be between 360 and 86400",
        path.display()
    );
    anyhow::ensure!(
        matches!(
            config.minimum_alert_level.as_str(),
            "green" | "orange" | "red"
        ),
        "{}: gdacs.minimum_alert_level must be green, orange, or red",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn alerts_are_opt_in_with_bounded_provider_settings() {
        let config = GdacsConfig::default();
        assert!(!config.enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());

        let mut invalid = Config::default();
        invalid.gdacs.minimum_alert_level = "blue".into();
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}
