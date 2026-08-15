use std::path::Path;

use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct TahomaConfig {
    pub enabled: bool,
    pub host: String,
    pub token: String,
    pub verify_tls: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for TahomaConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: String::new(),
            token: String::new(),
            verify_tls: false,
            poll_seconds: 60,
            timeout_seconds: 10,
        }
    }
}

pub(super) fn validate(config: &TahomaConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: tahoma.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: tahoma.timeout_seconds must be between 1 and 60",
        path.display()
    );
    anyhow::ensure!(
        config.token.len() <= 4_096 && !config.token.chars().any(char::is_control),
        "{}: tahoma.token is invalid",
        path.display()
    );
    if !config.host.trim().is_empty() {
        let host = Url::parse(config.host.trim()).map_err(|error| {
            anyhow::anyhow!("{}: tahoma.host is invalid: {error}", path.display())
        })?;
        anyhow::ensure!(
            host.scheme() == "https"
                && host.host_str().is_some()
                && host.username().is_empty()
                && host.password().is_none()
                && host.query().is_none()
                && host.fragment().is_none(),
            "{}: tahoma.host must be a credential-free HTTPS gateway origin",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            !config.host.trim().is_empty() && !config.token.trim().is_empty(),
            "{}: enabled TaHoma requires a gateway host and developer token",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_configuration_requires_a_safe_gateway_origin_and_token() {
        let mut config = TahomaConfig {
            enabled: true,
            host: "http://gateway.local:8443/path?token=bad".into(),
            token: "token".into(),
            ..TahomaConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.host = "https://gateway-1234.local:8443".into();
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }
}
