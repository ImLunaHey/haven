use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RpiPowerIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
}

pub(crate) fn apply(config: &mut config::RpiPowerConfig, enabled: bool, poll_seconds: u64) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_every_hot_reloadable_power_setting() {
        let mut config = config::RpiPowerConfig::default();
        apply(&mut config, true, 60);
        assert_eq!(
            config,
            config::RpiPowerConfig {
                enabled: true,
                poll_seconds: 60,
            }
        );
    }
}
