use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RoborockIntegrationSettings {
    pub enabled: bool,
    pub email: String,
    pub account_connected: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::RoborockConfig) -> RoborockIntegrationSettings {
    RoborockIntegrationSettings {
        enabled: config.enabled,
        email: config.email.clone(),
        account_connected: config.connected(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::RoborockConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    disconnect: bool,
) {
    if disconnect {
        *config = config::RoborockConfig {
            poll_seconds,
            timeout_seconds,
            ..config::RoborockConfig::default()
        };
    } else {
        config.enabled = enabled;
        config.poll_seconds = poll_seconds;
        config.timeout_seconds = timeout_seconds;
    }
}
