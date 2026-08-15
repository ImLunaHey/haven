use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TahomaIntegrationSettings {
    pub enabled: bool,
    pub host: String,
    pub token_configured: bool,
    pub verify_tls: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::TahomaConfig) -> TahomaIntegrationSettings {
    TahomaIntegrationSettings {
        enabled: config.enabled,
        host: config.host.clone(),
        token_configured: !config.token.trim().is_empty(),
        verify_tls: config.verify_tls,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    config: &mut config::TahomaConfig,
    enabled: bool,
    host: String,
    token: Option<String>,
    verify_tls: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.host = host.trim().trim_end_matches('/').to_owned();
    config.verify_tls = verify_tls;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if let Some(token) = token {
        config.token = token.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_redacts_and_omitted_token_is_preserved() {
        let mut config = config::TahomaConfig {
            token: "private".into(),
            ..config::TahomaConfig::default()
        };
        apply(
            &mut config,
            true,
            "https://gateway.local:8443/".into(),
            None,
            false,
            120,
            20,
        );
        assert_eq!(config.token, "private");
        assert_eq!(config.host, "https://gateway.local:8443");
        assert!(snapshot(&config).token_configured);
    }
}
