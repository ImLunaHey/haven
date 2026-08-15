use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NestIntegrationSettings {
    pub enabled: bool,
    pub project_id: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub subscription_name: String,
    pub client_secret_configured: bool,
    pub account_connected: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub event_poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::NestConfig) -> NestIntegrationSettings {
    NestIntegrationSettings {
        enabled: config.enabled,
        project_id: config.project_id.clone(),
        client_id: config.client_id.clone(),
        redirect_uri: config.redirect_uri.clone(),
        subscription_name: config.subscription_name.clone(),
        client_secret_configured: !config.client_secret.is_empty(),
        account_connected: config.connected(),
        poll_seconds: config.poll_seconds,
        event_poll_seconds: config.event_poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    config: &mut config::NestConfig,
    enabled: bool,
    project_id: String,
    client_id: String,
    client_secret: Option<String>,
    redirect_uri: String,
    subscription_name: String,
    poll_seconds: u64,
    event_poll_seconds: u64,
    timeout_seconds: u64,
    disconnect: bool,
) {
    config.enabled = enabled && !disconnect;
    config.project_id = project_id.trim().to_owned();
    config.client_id = client_id.trim().to_owned();
    if let Some(secret) = client_secret {
        config.client_secret = secret.trim().to_owned();
    }
    config.redirect_uri = redirect_uri.trim().to_owned();
    config.subscription_name = subscription_name.trim().to_owned();
    config.poll_seconds = poll_seconds;
    config.event_poll_seconds = event_poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if disconnect {
        config.access_token.clear();
        config.refresh_token.clear();
        config.expires_at = 0;
    }
}
