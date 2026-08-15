use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct TuyaCloudConfig {
    pub enabled: bool,
    pub region: String,
    pub access_id: String,
    pub access_secret: String,
    pub user_id: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for TuyaCloudConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            region: "central_europe".into(),
            access_id: String::new(),
            access_secret: String::new(),
            user_id: String::new(),
            poll_seconds: 60,
            timeout_seconds: 20,
        }
    }
}

impl TuyaCloudConfig {
    pub fn endpoint(&self) -> Option<&'static str> {
        match self.region.as_str() {
            "china" => Some("https://openapi.tuyacn.com/"),
            "western_america" => Some("https://openapi.tuyaus.com/"),
            "eastern_america" => Some("https://openapi-ueaz.tuyaus.com/"),
            "central_europe" => Some("https://openapi.tuyaeu.com/"),
            "western_europe" => Some("https://openapi-weaz.tuyaeu.com/"),
            "india" => Some("https://openapi.tuyain.com/"),
            _ => None,
        }
    }
}

pub(super) fn validate(config: &TuyaCloudConfig, key: &str, path: &Path) -> Result<()> {
    anyhow::ensure!(
        config.endpoint().is_some(),
        "{}: {key}.region is not supported",
        path.display()
    );
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: {key}.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: {key}.timeout_seconds must be between 1 and 60",
        path.display()
    );
    for (name, value) in [
        ("access_id", &config.access_id),
        ("access_secret", &config.access_secret),
        ("user_id", &config.user_id),
    ] {
        anyhow::ensure!(
            value.len() <= 256 && !value.chars().any(char::is_control),
            "{}: {key}.{name} is invalid",
            path.display()
        );
    }
    if config.enabled {
        anyhow::ensure!(
            !config.access_id.trim().is_empty()
                && !config.access_secret.trim().is_empty()
                && !config.user_id.trim().is_empty(),
            "{}: enabled {key} requires access_id, access_secret, and user_id",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_are_allowlisted_and_credentials_required_when_enabled() {
        let mut config = TuyaCloudConfig::default();
        assert!(validate(&config, "tuya", Path::new("test.toml")).is_ok());
        config.enabled = true;
        assert!(validate(&config, "tuya", Path::new("test.toml")).is_err());
        config.access_id = "access-id".into();
        config.access_secret = "access-secret".into();
        config.user_id = "user-id".into();
        assert!(validate(&config, "tuya", Path::new("test.toml")).is_ok());
        config.region = "custom_endpoint".into();
        assert!(validate(&config, "tuya", Path::new("test.toml")).is_err());
    }
}
