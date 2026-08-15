use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SwitchBotIntegrationSettings {
    pub enabled: bool,
    pub token_configured: bool,
    pub secret_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::SwitchBotConfig) -> SwitchBotIntegrationSettings {
    SwitchBotIntegrationSettings {
        enabled: config.enabled,
        token_configured: !config.token.trim().is_empty(),
        secret_configured: !config.secret.trim().is_empty(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::SwitchBotConfig,
    enabled: bool,
    token: Option<String>,
    secret: Option<String>,
    poll_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if let Some(token) = token {
        config.token = token.trim().to_owned();
    }
    if let Some(secret) = secret {
        config.secret = secret.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_redacts_and_omitted_credentials_are_preserved() {
        let mut config = config::SwitchBotConfig {
            token: "private-token".into(),
            secret: "private-secret".into(),
            ..config::SwitchBotConfig::default()
        };
        apply(&mut config, true, None, None, 120, 20);
        assert_eq!(config.token, "private-token");
        assert_eq!(config.secret, "private-secret");
        let snapshot = snapshot(&config);
        assert!(snapshot.token_configured);
        assert!(snapshot.secret_configured);
    }
}
