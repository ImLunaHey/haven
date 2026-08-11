use crate::config;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifCameraSettings {
    pub id: String,
    pub name: String,
    pub device_service: String,
    pub username: String,
    pub password_configured: bool,
    pub verify_tls: bool,
    pub preferred_profile: String,
    pub events_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifIntegrationSettings {
    pub enabled: bool,
    pub discovery_enabled: bool,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub event_pull_seconds: u64,
    #[ts(type = "number")]
    pub subscription_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub ffmpeg_path: String,
    pub cameras: Vec<OnvifCameraSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct OnvifCameraSettingsInput {
    pub id: String,
    pub name: String,
    pub device_service: String,
    pub username: String,
    pub password: Option<String>,
    pub verify_tls: bool,
    pub preferred_profile: String,
    pub events_enabled: bool,
}

pub(crate) struct Update {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub poll_seconds: u64,
    pub event_pull_seconds: u64,
    pub subscription_seconds: u64,
    pub timeout_seconds: u64,
    pub ffmpeg_path: String,
    pub cameras: Vec<OnvifCameraSettingsInput>,
}

pub(crate) fn apply(config: &mut config::OnvifConfig, update: Update) {
    let passwords = config
        .cameras
        .iter()
        .map(|camera| (camera.id.clone(), camera.password.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = update.enabled;
    config.discovery_enabled = update.discovery_enabled;
    config.scan_seconds = update.scan_seconds;
    config.search_seconds = update.search_seconds;
    config.poll_seconds = update.poll_seconds;
    config.event_pull_seconds = update.event_pull_seconds;
    config.subscription_seconds = update.subscription_seconds;
    config.timeout_seconds = update.timeout_seconds;
    config.ffmpeg_path = update.ffmpeg_path.trim().to_owned();
    config.cameras = update
        .cameras
        .into_iter()
        .map(|camera| config::OnvifCameraConfig {
            password: camera
                .password
                .unwrap_or_else(|| passwords.get(&camera.id).cloned().unwrap_or_default()),
            id: camera.id.trim().to_ascii_lowercase(),
            name: camera.name.trim().to_owned(),
            device_service: camera.device_service.trim().to_owned(),
            username: camera.username.trim().to_owned(),
            verify_tls: camera.verify_tls,
            preferred_profile: camera.preferred_profile.trim().to_owned(),
            events_enabled: camera.events_enabled,
        })
        .collect();
}

pub(crate) fn snapshot(config: &config::OnvifConfig) -> OnvifIntegrationSettings {
    OnvifIntegrationSettings {
        enabled: config.enabled,
        discovery_enabled: config.discovery_enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        poll_seconds: config.poll_seconds,
        event_pull_seconds: config.event_pull_seconds,
        subscription_seconds: config.subscription_seconds,
        timeout_seconds: config.timeout_seconds,
        ffmpeg_path: config.ffmpeg_path.clone(),
        cameras: config
            .cameras
            .iter()
            .map(|camera| OnvifCameraSettings {
                id: camera.id.clone(),
                name: camera.name.clone(),
                device_service: camera.device_service.clone(),
                username: camera.username.clone(),
                password_configured: !camera.password.is_empty(),
                verify_tls: camera.verify_tls,
                preferred_profile: camera.preferred_profile.clone(),
                events_enabled: camera.events_enabled,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_preserves_omitted_passwords_and_snapshot_hides_them() {
        let mut config = config::OnvifConfig {
            cameras: vec![config::OnvifCameraConfig {
                id: "front".into(),
                password: "secret".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        apply(
            &mut config,
            Update {
                enabled: true,
                discovery_enabled: true,
                scan_seconds: 300,
                search_seconds: 3,
                poll_seconds: 30,
                event_pull_seconds: 10,
                subscription_seconds: 300,
                timeout_seconds: 15,
                ffmpeg_path: " ffmpeg ".into(),
                cameras: vec![OnvifCameraSettingsInput {
                    id: "front".into(),
                    name: "Front Door".into(),
                    device_service: "http://10.0.0.20/onvif/device_service".into(),
                    username: "haven".into(),
                    password: None,
                    verify_tls: false,
                    preferred_profile: String::new(),
                    events_enabled: true,
                }],
            },
        );
        assert_eq!(config.cameras[0].password, "secret");
        assert!(snapshot(&config).cameras[0].password_configured);
    }
}
