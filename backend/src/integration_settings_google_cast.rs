use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct GoogleCastIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
}

pub(crate) fn apply(
    config: &mut config::GoogleCastConfig,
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
    fn updates_all_hot_reloadable_discovery_settings() {
        let mut config = config::GoogleCastConfig::default();
        apply(&mut config, true, 60, 4);
        assert_eq!(
            (config.enabled, config.scan_seconds, config.search_seconds),
            (true, 60, 4)
        );
    }
}
