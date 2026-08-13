use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct GdacsIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    pub minimum_alert_level: String,
}

pub(crate) fn snapshot(config: &config::GdacsConfig) -> GdacsIntegrationSettings {
    GdacsIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        minimum_alert_level: config.minimum_alert_level.clone(),
    }
}

pub(crate) fn apply(
    config: &mut config::GdacsConfig,
    enabled: bool,
    poll_seconds: u64,
    minimum_alert_level: String,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.minimum_alert_level = minimum_alert_level.trim().to_ascii_lowercase();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_and_normalises_every_hot_reloadable_setting() {
        let mut config = config::GdacsConfig::default();
        apply(&mut config, true, 600, " RED ".into());
        assert_eq!(
            snapshot(&config),
            GdacsIntegrationSettings {
                enabled: true,
                poll_seconds: 600,
                minimum_alert_level: "red".into(),
            }
        );
    }
}
