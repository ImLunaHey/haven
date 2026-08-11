use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RpiPowerConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
}

impl Default for RpiPowerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
        }
    }
}

pub(super) fn validate(config: &RpiPowerConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: Raspberry Pi power polling must be between 5 and 3600 seconds",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_checks_are_opt_in_and_bounded() {
        let config = RpiPowerConfig::default();
        assert!(!config.enabled);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
