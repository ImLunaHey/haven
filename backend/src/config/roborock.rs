use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RoborockConfig {
    pub enabled: bool,
    pub email: String,
    pub base_url: String,
    pub device_identifier: String,
    pub token: String,
    pub rriot_u: String,
    pub rriot_s: String,
    pub rriot_h: String,
    pub rriot_k: String,
    pub api_url: String,
    pub mqtt_url: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

impl Default for RoborockConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            email: String::new(),
            base_url: String::new(),
            device_identifier: String::new(),
            token: String::new(),
            rriot_u: String::new(),
            rriot_s: String::new(),
            rriot_h: String::new(),
            rriot_k: String::new(),
            api_url: String::new(),
            mqtt_url: String::new(),
            poll_seconds: 60,
            timeout_seconds: 20,
        }
    }
}

impl RoborockConfig {
    pub fn connected(&self) -> bool {
        [
            &self.email,
            &self.base_url,
            &self.device_identifier,
            &self.token,
            &self.rriot_u,
            &self.rriot_s,
            &self.rriot_h,
            &self.rriot_k,
            &self.api_url,
            &self.mqtt_url,
        ]
        .iter()
        .all(|value| !value.is_empty())
    }
}

pub(super) fn validate(config: &RoborockConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (30..=3_600).contains(&config.poll_seconds),
        "{}: roborock.poll_seconds must be between 30 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: roborock.timeout_seconds must be between 1 and 60",
        path.display()
    );
    if config.enabled {
        anyhow::ensure!(
            config.connected(),
            "{}: enabled Roborock requires a completed account login",
            path.display()
        );
    }
    for value in [
        &config.email,
        &config.base_url,
        &config.device_identifier,
        &config.token,
        &config.rriot_u,
        &config.rriot_s,
        &config.rriot_h,
        &config.rriot_k,
        &config.api_url,
        &config.mqtt_url,
    ] {
        anyhow::ensure!(
            value.len() <= 4096 && !value.chars().any(char::is_control),
            "{}: Roborock account data is invalid",
            path.display()
        );
    }
    Ok(())
}
