use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct FloIntegrationSettings {
    pub enabled: bool,
    pub username: String,
    pub password_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::FloConfig) -> FloIntegrationSettings {
    FloIntegrationSettings {
        enabled: config.enabled,
        username: config.username.clone(),
        password_configured: !config.password.is_empty(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::FloConfig,
    enabled: bool,
    username: String,
    password: Option<String>,
    poll_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.username = username.trim().to_owned();
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if let Some(password) = password {
        config.password = password;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn password_is_redacted_and_omission_preserves_it() {
        let mut config = config::FloConfig {
            password: "private".into(),
            ..config::FloConfig::default()
        };
        apply(&mut config, true, "owner@example.com".into(), None, 120, 20);
        assert_eq!(config.password, "private");
        assert!(snapshot(&config).password_configured);
    }
}
