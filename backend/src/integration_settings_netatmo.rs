use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NetatmoIntegrationSettings {
    pub enabled: bool,
    pub client_id: String,
    pub redirect_uri: String,
    pub scopes: String,
    pub webhook_url: String,
    pub client_secret_configured: bool,
    pub account_connected: bool,
    pub webhook_secret_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub event_poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::NetatmoConfig) -> NetatmoIntegrationSettings {
    NetatmoIntegrationSettings {
        enabled: config.enabled,
        client_id: config.client_id.clone(),
        redirect_uri: config.redirect_uri.clone(),
        scopes: config.scopes.clone(),
        webhook_url: config.webhook_url.clone(),
        client_secret_configured: !config.client_secret.is_empty(),
        account_connected: config.connected(),
        webhook_secret_configured: !config.webhook_secret.is_empty(),
        poll_seconds: config.poll_seconds,
        event_poll_seconds: config.event_poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    config: &mut config::NetatmoConfig,
    enabled: bool,
    client_id: String,
    client_secret: Option<String>,
    redirect_uri: String,
    scopes: String,
    webhook_url: String,
    webhook_secret: Option<String>,
    poll_seconds: u64,
    event_poll_seconds: u64,
    timeout_seconds: u64,
    disconnect: bool,
) {
    config.enabled = enabled && !disconnect;
    config.client_id = client_id.trim().into();
    if let Some(value) = client_secret {
        config.client_secret = value.trim().into();
    }
    config.redirect_uri = redirect_uri.trim().into();
    config.scopes = scopes
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    config.webhook_url = webhook_url.trim().into();
    if let Some(value) = webhook_secret {
        config.webhook_secret = value.trim().into();
    }
    config.poll_seconds = poll_seconds;
    config.event_poll_seconds = event_poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if disconnect {
        config.access_token.clear();
        config.refresh_token.clear();
        config.expires_at = 0;
    }
}
