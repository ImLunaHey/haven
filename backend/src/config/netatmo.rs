use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NetatmoConfig {
    pub enabled: bool,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub scopes: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub webhook_url: String,
    pub webhook_secret: String,
    pub poll_seconds: u64,
    pub event_poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for NetatmoConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: String::new(),
            scopes: "read_thermostat write_thermostat read_station read_homecoach read_camera write_camera access_camera read_presence write_presence access_presence read_doorbell access_doorbell read_smokedetector read_carbonmonoxidedetector".into(),
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at: 0,
            webhook_url: String::new(),
            webhook_secret: String::new(),
            poll_seconds: 300,
            event_poll_seconds: 60,
            timeout_seconds: 20,
        }
    }
}

impl NetatmoConfig {
    pub fn credentials_configured(&self) -> bool {
        !self.client_id.trim().is_empty()
            && !self.client_secret.is_empty()
            && !self.redirect_uri.trim().is_empty()
    }

    pub fn connected(&self) -> bool {
        self.credentials_configured()
            && !self.access_token.is_empty()
            && !self.refresh_token.is_empty()
    }
}

pub(super) fn validate(config: &NetatmoConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: netatmo.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (15..=600).contains(&config.event_poll_seconds),
        "{}: netatmo.event_poll_seconds must be between 15 and 600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: netatmo.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for value in [
        &config.client_id,
        &config.client_secret,
        &config.redirect_uri,
        &config.scopes,
        &config.access_token,
        &config.refresh_token,
        &config.webhook_url,
        &config.webhook_secret,
    ] {
        anyhow::ensure!(
            value.len() <= 4_096 && !value.chars().any(char::is_control),
            "{}: Netatmo account data is invalid",
            path.display()
        );
    }
    for (name, value) in [
        ("redirect_uri", &config.redirect_uri),
        ("webhook_url", &config.webhook_url),
    ] {
        if !value.is_empty() {
            let url = reqwest::Url::parse(value)?;
            anyhow::ensure!(
                matches!(url.scheme(), "http" | "https"),
                "{}: netatmo.{name} must be an HTTP or HTTPS URL",
                path.display()
            );
        }
    }
    if !config.webhook_url.is_empty() {
        let url = reqwest::Url::parse(&config.webhook_url)?;
        anyhow::ensure!(
            url.scheme() == "https",
            "{}: netatmo.webhook_url must use HTTPS",
            path.display()
        );
        anyhow::ensure!(
            config.webhook_secret.len() >= 24,
            "{}: netatmo webhook delivery requires a secret of at least 24 characters",
            path.display()
        );
        anyhow::ensure!(
            url.path().ends_with(&format!(
                "/api/integrations/netatmo/webhook/{}",
                config.webhook_secret
            )),
            "{}: netatmo.webhook_url must end with Haven's Netatmo webhook path and configured secret",
            path.display()
        );
    }
    anyhow::ensure!(
        config
            .scopes
            .split_ascii_whitespace()
            .all(|scope| scope.len() <= 64
                && scope
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')),
        "{}: netatmo.scopes contains an invalid OAuth scope",
        path.display()
    );
    if config.enabled {
        anyhow::ensure!(
            config.connected(),
            "{}: enabled Netatmo requires completed OAuth",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_account_requires_oauth() {
        assert!(
            validate(
                &NetatmoConfig {
                    enabled: true,
                    ..Default::default()
                },
                Path::new("test.toml")
            )
            .is_err()
        );
    }

    #[test]
    fn webhook_requires_matching_secret_path() {
        let valid = NetatmoConfig {
            webhook_url:
                "https://haven.example/api/integrations/netatmo/webhook/0123456789abcdefghijklmn"
                    .into(),
            webhook_secret: "0123456789abcdefghijklmn".into(),
            ..Default::default()
        };
        assert!(validate(&valid, Path::new("test.toml")).is_ok());

        let mismatched = NetatmoConfig {
            webhook_url: "https://haven.example/api/integrations/netatmo/webhook/not-the-secret"
                .into(),
            ..valid.clone()
        };
        assert!(validate(&mismatched, Path::new("test.toml")).is_err());

        let short = NetatmoConfig {
            webhook_url: "https://haven.example/api/integrations/netatmo/webhook/short".into(),
            webhook_secret: "short".into(),
            ..Default::default()
        };
        assert!(validate(&short, Path::new("test.toml")).is_err());
    }
}
