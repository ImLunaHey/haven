use crate::{
    config::{SamsungTvConfig, SamsungTvDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::Result;
use std::path::Path;

mod commands;
mod discovery;
mod rest;
mod service;
mod state;
mod tokens;
mod websocket;

pub use service::{SamsungTvAuthorizationInput, SamsungTvDeviceSummary, SamsungTvService};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SamsungTvCandidate {
    pub configured_id: Option<String>,
    pub configured_name: Option<String>,
    pub host: String,
    pub port: u16,
    pub mac: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SamsungTvApp {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SamsungTvDevice {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub mac: Option<String>,
    pub model: Option<String>,
    pub software_version: Option<String>,
    pub network_type: Option<String>,
    pub resolution: Option<String>,
    pub frame_tv: bool,
    pub power_on: bool,
    pub authorized: bool,
    pub apps: Vec<SamsungTvApp>,
}

pub async fn discover(config: &SamsungTvConfig) -> Result<Vec<SamsungTvDevice>> {
    discovery::discover(config).await
}

pub async fn observe(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: Option<&str>,
) -> Result<(SamsungTvDevice, Option<String>, Vec<ObservedCapability>)> {
    let mut snapshot = rest::refresh(device, config.timeout_seconds).await?;
    snapshot.authorized = false;
    let mut new_token = None;
    if let Some(token) = token {
        if let Ok(authorization) =
            websocket::authorize_and_read_apps(&snapshot, Some(token), config.timeout_seconds).await
        {
            snapshot.authorized = true;
            snapshot.apps = authorization.apps;
            new_token = Some(authorization.token);
        }
    }
    let observations = state::observations(&snapshot);
    Ok((snapshot, new_token, observations))
}

pub async fn authorize(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
) -> Result<(String, Vec<SamsungTvApp>)> {
    let authorization =
        websocket::authorize_and_read_apps(device, None, config.timeout_seconds.max(31)).await?;
    Ok((authorization.token, authorization.apps))
}

pub async fn command(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: Option<&str>,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Option<String>> {
    commands::execute(config, device, token, kind, value).await
}

pub fn observations(device: &SamsungTvDevice) -> Vec<ObservedCapability> {
    state::observations(device)
}

pub fn token_storage_path(value: &str) -> Result<&Path> {
    service::storage_path(value)
}

pub fn configured_candidate(device: &SamsungTvDeviceConfig) -> SamsungTvCandidate {
    SamsungTvCandidate {
        configured_id: Some(device.id.clone()),
        configured_name: Some(device.name.clone()),
        host: device.host.clone(),
        port: device.port,
        mac: (!device.mac.is_empty()).then(|| device.mac.clone()),
    }
}

pub fn address(id: &str) -> String {
    format!("samsung-tv:{}", id.trim().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_protocol_scoped_and_stable() {
        assert_eq!(address(" TV-123 "), "samsung-tv:tv-123");
    }
}
