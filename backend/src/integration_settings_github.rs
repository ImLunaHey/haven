use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct GithubIntegrationSettings {
    pub enabled: bool,
    pub owner: String,
    pub repository: String,
    pub token_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
}

pub(crate) fn snapshot(config: &config::GithubConfig) -> GithubIntegrationSettings {
    GithubIntegrationSettings {
        enabled: config.enabled,
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        token_configured: !config.token.trim().is_empty(),
        poll_seconds: config.poll_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::GithubConfig,
    enabled: bool,
    owner: String,
    repository: String,
    token: Option<String>,
    poll_seconds: u64,
) {
    config.enabled = enabled;
    config.owner = owner.trim().to_owned();
    config.repository = repository.trim().trim_end_matches(".git").to_owned();
    config.poll_seconds = poll_seconds;
    if let Some(token) = token {
        config.token = token.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_redact_and_updates_preserve_a_stored_token() {
        let mut config = config::GithubConfig {
            token: "private-token".into(),
            ..config::GithubConfig::default()
        };
        apply(
            &mut config,
            true,
            " ImLunaHey ".into(),
            "nixos-configs.git".into(),
            None,
            900,
        );
        assert_eq!(config.token, "private-token");
        assert_eq!(config.repository, "nixos-configs");
        assert_eq!(
            snapshot(&config),
            GithubIntegrationSettings {
                enabled: true,
                owner: "ImLunaHey".into(),
                repository: "nixos-configs".into(),
                token_configured: true,
                poll_seconds: 900
            }
        );
    }

    #[test]
    fn explicit_empty_token_clears_the_secret() {
        let mut config = config::GithubConfig {
            token: "private-token".into(),
            ..config::GithubConfig::default()
        };
        apply(
            &mut config,
            false,
            String::new(),
            String::new(),
            Some(" ".into()),
            600,
        );
        assert!(config.token.is_empty());
    }
}
