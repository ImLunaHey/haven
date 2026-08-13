use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct GithubConfig {
    pub enabled: bool,
    pub owner: String,
    pub repository: String,
    pub token: String,
    pub poll_seconds: u64,
}

impl Default for GithubConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            owner: String::new(),
            repository: String::new(),
            token: String::new(),
            poll_seconds: 600,
        }
    }
}

pub(super) fn validate(config: &GithubConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (120..=86_400).contains(&config.poll_seconds),
        "{}: github.poll_seconds must be between 120 and 86400",
        path.display()
    );
    if config.enabled || !config.owner.trim().is_empty() || !config.repository.trim().is_empty() {
        anyhow::ensure!(
            valid_owner(&config.owner),
            "{}: github.owner must be a valid account name",
            path.display()
        );
        anyhow::ensure!(
            valid_repository(&config.repository),
            "{}: github.repository must be a valid repository name",
            path.display()
        );
    }
    anyhow::ensure!(
        config.token.len() <= 1_024 && !config.token.chars().any(char::is_control),
        "{}: github.token is invalid",
        path.display()
    );
    Ok(())
}

fn valid_owner(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 39
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn valid_repository(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 100
        && value != "."
        && value != ".."
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_disabled_and_rate_limited() {
        let config = GithubConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.poll_seconds, 600);
    }

    #[test]
    fn validates_repository_identity_and_optional_token() {
        let valid = GithubConfig {
            enabled: true,
            owner: "ImLunaHey".into(),
            repository: "home-automation.rs".into(),
            token: "github_pat_private".into(),
            ..GithubConfig::default()
        };
        assert!(validate(&valid, Path::new("test.toml")).is_ok());
        for (owner, repository) in [("-owner", "repo"), ("owner", "../repo"), ("", "repo")] {
            let invalid = GithubConfig {
                owner: owner.into(),
                repository: repository.into(),
                ..valid.clone()
            };
            assert!(validate(&invalid, Path::new("test.toml")).is_err());
        }
    }
}
