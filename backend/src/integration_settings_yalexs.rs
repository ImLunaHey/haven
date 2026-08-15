use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct YaleXsIntegrationSettings {
    pub enabled: bool,
    pub client_id: String,
    pub redirect_uri: String,
    pub client_secret_configured: bool,
    pub account_connected: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}
pub(crate) fn snapshot(config: &config::YaleXsConfig) -> YaleXsIntegrationSettings {
    YaleXsIntegrationSettings {
        enabled: config.enabled,
        client_id: config.client_id.clone(),
        redirect_uri: config.redirect_uri.clone(),
        client_secret_configured: !config.client_secret.is_empty(),
        account_connected: config.connected(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    config: &mut config::YaleXsConfig,
    enabled: bool,
    client_id: String,
    client_secret: Option<String>,
    redirect_uri: String,
    poll_seconds: u64,
    timeout_seconds: u64,
    disconnect: bool,
) {
    config.enabled = enabled && !disconnect;
    config.client_id = client_id.trim().into();
    if let Some(value) = client_secret {
        config.client_secret = value.trim().into();
    }
    config.redirect_uri = redirect_uri.trim().into();
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if disconnect {
        config.access_token.clear();
        config.refresh_token.clear();
        config.expires_at = 0;
    }
}
