use anyhow::Result;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct OnvifConfig {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub poll_seconds: u64,
    pub event_pull_seconds: u64,
    pub subscription_seconds: u64,
    pub timeout_seconds: u64,
    pub ffmpeg_path: String,
    pub cameras: Vec<OnvifCameraConfig>,
}

impl Default for OnvifConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_enabled: true,
            scan_seconds: 300,
            search_seconds: 3,
            poll_seconds: 30,
            event_pull_seconds: 10,
            subscription_seconds: 300,
            timeout_seconds: 15,
            ffmpeg_path: "ffmpeg".into(),
            cameras: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct OnvifCameraConfig {
    pub id: String,
    pub name: String,
    pub device_service: String,
    pub username: String,
    pub password: String,
    pub verify_tls: bool,
    pub preferred_profile: String,
    pub events_enabled: bool,
}

pub(super) fn validate(config: &OnvifConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && (5..=3_600).contains(&config.poll_seconds)
            && (1..=25).contains(&config.event_pull_seconds)
            && (60..=3_600).contains(&config.subscription_seconds)
            && (2..=30).contains(&config.timeout_seconds)
            && config.event_pull_seconds < config.timeout_seconds,
        "{}: ONVIF scan, search, poll, event, subscription and timeout intervals are invalid",
        path.display()
    );
    anyhow::ensure!(
        !config.ffmpeg_path.trim().is_empty()
            && config.ffmpeg_path.len() <= 4_096
            && !config.ffmpeg_path.contains('\0'),
        "{}: ONVIF ffmpeg_path must be a valid executable path",
        path.display()
    );
    anyhow::ensure!(
        config.cameras.len() <= 128,
        "{}: ONVIF supports at most 128 configured cameras",
        path.display()
    );
    let mut ids = HashSet::new();
    for camera in &config.cameras {
        let id = camera.id.trim();
        let endpoint = Url::parse(camera.device_service.trim());
        anyhow::ensure!(
            !id.is_empty()
                && id.len() <= 80
                && id
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric()
                        || matches!(character, '-' | '_'))
                && ids.insert(id.to_ascii_lowercase())
                && !camera.name.trim().is_empty()
                && camera.name.len() <= 100
                && endpoint.is_ok_and(|endpoint| {
                    matches!(endpoint.scheme(), "http" | "https")
                        && endpoint.host_str().is_some()
                        && endpoint.username().is_empty()
                        && endpoint.password().is_none()
                })
                && camera.username.is_empty() == camera.password.is_empty()
                && camera.username.len() <= 256
                && camera.password.len() <= 4_096
                && camera.preferred_profile.len() <= 256
                && !camera.preferred_profile.contains(['\0', '\r', '\n']),
            "{}: each ONVIF camera needs a unique safe id, name, credential-free HTTP(S) device service, paired credentials, and a safe profile token",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_a_local_authenticated_camera() {
        let config: Config = toml::from_str(
            r#"[onvif]
enabled = true
event_pull_seconds = 10
timeout_seconds = 15

[[onvif.cameras]]
id = "front-door"
name = "Front Door"
device_service = "http://10.0.0.20/onvif/device_service"
username = "haven"
password = "secret"
verify_tls = false
events_enabled = true"#,
        )
        .expect("config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_credentials_in_urls_and_unpaired_secrets() {
        let config: Config = toml::from_str(
            r#"[[onvif.cameras]]
id = "front-door"
name = "Front Door"
device_service = "http://admin@10.0.0.20/onvif/device_service"
username = "haven""#,
        )
        .expect("config shape");
        assert!(config.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn requires_pull_timeout_headroom() {
        let mut config = Config::default();
        config.onvif.event_pull_seconds = 15;
        config.onvif.timeout_seconds = 15;
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
