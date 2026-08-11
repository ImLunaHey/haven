use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SonosIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn apply(config: &mut config::SonosConfig, settings: SonosIntegrationSettings) {
    config.enabled = settings.enabled;
    config.scan_seconds = settings.scan_seconds;
    config.search_seconds = settings.search_seconds;
    config.poll_seconds = settings.poll_seconds;
    config.timeout_seconds = settings.timeout_seconds;
}

pub(crate) fn snapshot(config: &config::SonosConfig) -> SonosIntegrationSettings {
    SonosIntegrationSettings {
        enabled: config.enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_every_hot_reloadable_setting() {
        let mut config = config::SonosConfig::default();
        apply(
            &mut config,
            SonosIntegrationSettings {
                enabled: true,
                scan_seconds: 90,
                search_seconds: 4,
                poll_seconds: 12,
                timeout_seconds: 8,
            },
        );
        assert!(config.enabled);
        assert_eq!(config.poll_seconds, 12);
        assert_eq!(snapshot(&config).timeout_seconds, 8);
    }
}
