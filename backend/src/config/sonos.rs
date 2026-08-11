use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SonosConfig {
    pub enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for SonosConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scan_seconds: 60,
            search_seconds: 3,
            poll_seconds: 10,
            timeout_seconds: 5,
        }
    }
}

pub(super) fn validate(config: &SonosConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (5..=3_600).contains(&config.poll_seconds)
            && (1..=30).contains(&config.timeout_seconds),
        "{}: Sonos scan, search, poll and request timing values are out of range",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_bounded_hot_reloadable_local_discovery() {
        let config: Config = toml::from_str(
            r#"[sonos]
enabled = true
scan_seconds = 120
search_seconds = 4
poll_seconds = 15
timeout_seconds = 8"#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_busy_or_unbounded_polling() {
        let mut config = Config::default();
        config.sonos.poll_seconds = 1;
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
