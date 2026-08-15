use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ReolinkHostSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_tls: bool,
    pub username: String,
    pub password_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ReolinkHostSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_tls: bool,
    pub username: String,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ReolinkIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub cameras: Vec<ReolinkHostSettings>,
}

pub(crate) fn snapshot(config: &config::ReolinkConfig) -> ReolinkIntegrationSettings {
    ReolinkIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        cameras: config
            .cameras
            .iter()
            .map(|camera| ReolinkHostSettings {
                id: camera.id.clone(),
                name: camera.name.clone(),
                host: camera.host.clone(),
                port: camera.port,
                use_https: camera.use_https,
                verify_tls: camera.verify_tls,
                username: camera.username.clone(),
                password_configured: !camera.password.is_empty(),
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut config::ReolinkConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    cameras: Vec<ReolinkHostSettingsInput>,
) {
    let passwords = config
        .cameras
        .iter()
        .map(|camera| (camera.id.clone(), camera.password.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.cameras = cameras
        .into_iter()
        .map(|camera| config::ReolinkHostConfig {
            password: camera
                .password
                .unwrap_or_else(|| passwords.get(camera.id.trim()).cloned().unwrap_or_default()),
            id: camera.id.trim().into(),
            name: camera.name.trim().into(),
            host: camera.host.trim().into(),
            port: camera.port,
            use_https: camera.use_https,
            verify_tls: camera.verify_tls,
            username: camera.username.trim().into(),
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_and_preserves_camera_passwords() {
        let mut config = config::ReolinkConfig {
            cameras: vec![config::ReolinkHostConfig {
                id: "front".into(),
                name: "Front".into(),
                host: "camera.local".into(),
                username: "haven".into(),
                password: "private".into(),
                ..config::ReolinkHostConfig::default()
            }],
            ..config::ReolinkConfig::default()
        };
        assert!(snapshot(&config).cameras[0].password_configured);
        apply(
            &mut config,
            true,
            15,
            8,
            vec![ReolinkHostSettingsInput {
                id: " front ".into(),
                name: " Front door ".into(),
                host: " 192.0.2.20 ".into(),
                port: 443,
                use_https: true,
                verify_tls: false,
                username: " haven ".into(),
                password: None,
            }],
        );
        assert_eq!(config.cameras[0].password, "private");
        assert_eq!(config.cameras[0].host, "192.0.2.20");
    }
}
