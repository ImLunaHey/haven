use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct UnifiConfig {
    pub enabled: bool,
    pub protect_enabled: bool,
    pub base_url: String,
    pub site: String,
    pub api_key: String,
    pub username: String,
    pub password: String,
    pub poll_seconds: u64,
    pub verify_tls: bool,
}

impl Default for UnifiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            protect_enabled: true,
            base_url: "https://192.168.1.1".into(),
            site: "default".into(),
            api_key: String::new(),
            username: String::new(),
            password: String::new(),
            poll_seconds: 30,
            verify_tls: true,
        }
    }
}

pub(super) fn validate(config: &UnifiConfig, path: &Path) -> Result<()> {
    if !config.enabled {
        return Ok(());
    }
    anyhow::ensure!(
        config.base_url.starts_with("https://") || config.base_url.starts_with("http://"),
        "{}: unifi.base_url must be an http or https URL",
        path.display()
    );
    anyhow::ensure!(
        !config.site.trim().is_empty(),
        "{}: unifi.site cannot be empty",
        path.display()
    );
    anyhow::ensure!(
        !config.api_key.trim().is_empty()
            || (!config.username.trim().is_empty() && !config.password.is_empty()),
        "{}: enabled UniFi requires an API key or username and password",
        path.display()
    );
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: unifi.poll_seconds must be between 5 and 3600",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn enabled_controller_requires_credentials() {
        let missing: Config =
            toml::from_str("[unifi]\nenabled = true").expect("valid config shape");
        assert!(missing.validate(Path::new("test.toml")).is_err());
        let configured: Config = toml::from_str(
            "[unifi]\nenabled = true\nbase_url = 'https://unifi.local'\napi_key = 'secret'\npoll_seconds = 15",
        )
        .expect("valid config");
        assert!(configured.validate(Path::new("test.toml")).is_ok());
    }
}
