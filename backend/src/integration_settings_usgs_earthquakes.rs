use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UsgsEarthquakesIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
}

pub(crate) fn snapshot(
    config: &config::UsgsEarthquakesConfig,
) -> UsgsEarthquakesIntegrationSettings {
    UsgsEarthquakesIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
    }
}

pub(crate) fn apply(config: &mut config::UsgsEarthquakesConfig, enabled: bool, poll_seconds: u64) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_every_hot_reloadable_setting() {
        let mut config = config::UsgsEarthquakesConfig::default();
        apply(&mut config, true, 300);
        assert_eq!(
            snapshot(&config),
            UsgsEarthquakesIntegrationSettings {
                enabled: true,
                poll_seconds: 300,
            }
        );
    }
}
