use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct IppIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub discovery_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub verify_tls: bool,
}

pub(crate) fn apply(
    config: &mut config::IppConfig,
    enabled: bool,
    discovery_seconds: u64,
    search_seconds: u64,
    timeout_seconds: u64,
    verify_tls: bool,
) {
    config.enabled = enabled;
    config.discovery_seconds = discovery_seconds;
    config.search_seconds = search_seconds;
    config.timeout_seconds = timeout_seconds;
    config.verify_tls = verify_tls;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_every_hot_reloadable_printer_setting() {
        let mut config = config::IppConfig::default();
        apply(&mut config, true, 120, 5, 10, true);
        assert_eq!(
            config,
            config::IppConfig {
                enabled: true,
                discovery_seconds: 120,
                search_seconds: 5,
                timeout_seconds: 10,
                verify_tls: true,
            }
        );
    }
}
