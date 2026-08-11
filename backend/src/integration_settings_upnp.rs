use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpnpIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn apply(
    config: &mut config::UpnpConfig,
    enabled: bool,
    scan_seconds: u64,
    search_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.scan_seconds = scan_seconds;
    config.search_seconds = search_seconds;
    config.timeout_seconds = timeout_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_all_hot_reloadable_timing() {
        let mut config = config::UpnpConfig::default();
        apply(&mut config, true, 120, 4, 8);
        assert!(config.enabled);
        assert_eq!(
            (
                config.scan_seconds,
                config.search_seconds,
                config.timeout_seconds
            ),
            (120, 4, 8)
        );
    }
}
