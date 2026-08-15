use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NestConfig {
    pub enabled: bool,
    pub project_id: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub subscription_name: String,
    pub poll_seconds: u64,
    pub event_poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for NestConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            project_id: String::new(),
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: String::new(),
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at: 0,
            subscription_name: String::new(),
            poll_seconds: 60,
            event_poll_seconds: 10,
            timeout_seconds: 20,
        }
    }
}

impl NestConfig {
    pub fn credentials_configured(&self) -> bool {
        !self.project_id.trim().is_empty()
            && !self.client_id.trim().is_empty()
            && !self.client_secret.is_empty()
            && !self.redirect_uri.trim().is_empty()
    }

    pub fn connected(&self) -> bool {
        self.credentials_configured()
            && !self.access_token.is_empty()
            && !self.refresh_token.is_empty()
    }
}

pub(super) fn validate(config: &NestConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: nest.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (5..=300).contains(&config.event_poll_seconds),
        "{}: nest.event_poll_seconds must be between 5 and 300",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: nest.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for value in [
        &config.project_id,
        &config.client_id,
        &config.client_secret,
        &config.redirect_uri,
        &config.access_token,
        &config.refresh_token,
        &config.subscription_name,
    ] {
        anyhow::ensure!(
            value.len() <= 4_096 && !value.chars().any(char::is_control),
            "{}: Nest account data is invalid",
            path.display()
        );
    }
    if !config.redirect_uri.is_empty() {
        let uri = reqwest::Url::parse(&config.redirect_uri)?;
        anyhow::ensure!(
            matches!(uri.scheme(), "http" | "https"),
            "{}: nest.redirect_uri must be an HTTP or HTTPS URL",
            path.display()
        );
    }
    if !config.subscription_name.is_empty() {
        anyhow::ensure!(
            config.subscription_name.starts_with("projects/")
                && config.subscription_name.contains("/subscriptions/"),
            "{}: nest.subscription_name must be a full Pub/Sub subscription name",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            config.connected(),
            "{}: enabled Nest requires a completed Device Access connection",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_account_requires_completed_oauth() {
        let config = NestConfig {
            enabled: true,
            ..NestConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
