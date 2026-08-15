use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct YaleXsConfig {
    pub enabled: bool,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for YaleXsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: String::new(),
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at: 0,
            poll_seconds: 30,
            timeout_seconds: 20,
        }
    }
}

impl YaleXsConfig {
    pub fn credentials_configured(&self) -> bool {
        !self.client_id.is_empty()
            && !self.client_secret.is_empty()
            && !self.redirect_uri.is_empty()
    }
    pub fn connected(&self) -> bool {
        self.credentials_configured()
            && !self.access_token.is_empty()
            && !self.refresh_token.is_empty()
    }
}

pub(super) fn validate(config: &YaleXsConfig, name: &str, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=3_600).contains(&config.poll_seconds),
        "{}: {name}.poll_seconds must be between 15 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: {name}.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for value in [
        &config.client_id,
        &config.client_secret,
        &config.redirect_uri,
        &config.access_token,
        &config.refresh_token,
    ] {
        anyhow::ensure!(
            value.len() <= 4096 && !value.chars().any(char::is_control),
            "{}: {name} account data is invalid",
            path.display()
        );
    }
    if !config.redirect_uri.is_empty() {
        let url = reqwest::Url::parse(&config.redirect_uri)?;
        anyhow::ensure!(
            matches!(url.scheme(), "http" | "https"),
            "{}: {name}.redirect_uri must be HTTP or HTTPS",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            config.connected(),
            "{}: enabled {name} requires completed OAuth",
            path.display()
        );
    }
    Ok(())
}
