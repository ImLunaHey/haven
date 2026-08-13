use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RailIntegrationSettings {
    pub enabled: bool,
    pub eurostar_enabled: bool,
    pub sncf_enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub static_refresh_hours: u64,
}

pub(crate) fn snapshot(config: &config::RailConfig) -> RailIntegrationSettings {
    RailIntegrationSettings {
        enabled: config.eurostar_enabled || config.sncf_enabled,
        eurostar_enabled: config.eurostar_enabled,
        sncf_enabled: config.sncf_enabled,
        poll_seconds: config.poll_seconds,
        static_refresh_hours: config.static_refresh_hours,
    }
}

pub(crate) fn apply(
    config: &mut config::RailConfig,
    eurostar_enabled: bool,
    sncf_enabled: bool,
    poll_seconds: u64,
    static_refresh_hours: u64,
) {
    config.eurostar_enabled = eurostar_enabled;
    config.sncf_enabled = sncf_enabled;
    config.poll_seconds = poll_seconds;
    config.static_refresh_hours = static_refresh_hours;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_is_derived_from_individual_feeds() {
        let config = config::RailConfig {
            eurostar_enabled: true,
            ..config::RailConfig::default()
        };
        assert!(snapshot(&config).enabled);
    }
}
