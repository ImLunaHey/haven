use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SmartThingsIntegrationSettings {
    pub enabled: bool,
    pub access_token_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::SmartThingsConfig) -> SmartThingsIntegrationSettings {
    SmartThingsIntegrationSettings {
        enabled: config.enabled,
        access_token_configured: !config.access_token.trim().is_empty(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::SmartThingsConfig,
    enabled: bool,
    access_token: Option<String>,
    poll_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if let Some(access_token) = access_token {
        config.access_token = access_token.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_redacts_and_update_preserves_a_stored_token() {
        let mut config = config::SmartThingsConfig {
            access_token: "private-token".into(),
            ..config::SmartThingsConfig::default()
        };
        apply(&mut config, true, None, 120, 15);
        assert_eq!(config.access_token, "private-token");
        assert_eq!(
            snapshot(&config),
            SmartThingsIntegrationSettings {
                enabled: true,
                access_token_configured: true,
                poll_seconds: 120,
                timeout_seconds: 15,
            }
        );
    }

    #[test]
    fn explicit_empty_token_clears_the_secret() {
        let mut config = config::SmartThingsConfig {
            access_token: "private-token".into(),
            ..config::SmartThingsConfig::default()
        };
        apply(&mut config, false, Some(" ".into()), 60, 20);
        assert!(config.access_token.is_empty());
    }
}
