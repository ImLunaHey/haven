use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
}

pub(crate) fn snapshot(config: &config::AppleTvConfig) -> AppleTvIntegrationSettings {
    AppleTvIntegrationSettings {
        enabled: config.enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
    }
}

pub(crate) fn apply(config: &mut config::AppleTvConfig, settings: AppleTvIntegrationSettings) {
    config.enabled = settings.enabled;
    config.scan_seconds = settings.scan_seconds;
    config.search_seconds = settings.search_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_discovery_timing_hot_reloads() {
        let mut config = config::AppleTvConfig::default();
        apply(
            &mut config,
            AppleTvIntegrationSettings {
                enabled: true,
                scan_seconds: 60,
                search_seconds: 4,
            },
        );
        assert!(config.enabled);
        assert_eq!(config.scan_seconds, 60);
    }
}
