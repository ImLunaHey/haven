use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RingIntegrationSettings {
    pub enabled: bool,
    pub username: String,
    pub account_connected: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::RingConfig) -> RingIntegrationSettings {
    RingIntegrationSettings {
        enabled: config.enabled,
        username: config.username.clone(),
        account_connected: config.connected(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::RingConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    disconnect: bool,
) {
    if disconnect {
        *config = config::RingConfig {
            poll_seconds,
            timeout_seconds,
            ..config::RingConfig::default()
        };
    } else {
        config.enabled = enabled;
        config.poll_seconds = poll_seconds;
        config.timeout_seconds = timeout_seconds;
    }
}
