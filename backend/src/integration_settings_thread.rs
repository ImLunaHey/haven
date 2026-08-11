use crate::config::ThreadConfig;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ThreadIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
}

pub(crate) fn snapshot(config: &ThreadConfig) -> ThreadIntegrationSettings {
    ThreadIntegrationSettings {
        enabled: config.enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
    }
}

pub(crate) fn apply(
    config: &mut ThreadConfig,
    enabled: bool,
    scan_seconds: u64,
    search_seconds: u64,
) {
    config.enabled = enabled;
    config.scan_seconds = scan_seconds;
    config.search_seconds = search_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_every_hot_reloadable_discovery_setting() {
        let mut config = ThreadConfig::default();

        apply(&mut config, false, 120, 8);

        assert_eq!(
            snapshot(&config),
            ThreadIntegrationSettings {
                enabled: false,
                scan_seconds: 120,
                search_seconds: 8,
            }
        );
    }
}
