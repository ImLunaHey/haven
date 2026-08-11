use anyhow::Result;

use crate::{
    config::RokuConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

mod client;
mod codec;
mod commands;
mod discovery;
mod state;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RokuDevice {
    pub id: String,
    pub base_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RokuApp {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RokuSnapshot {
    pub device_id: String,
    pub name: String,
    pub manufacturer: String,
    pub model: Option<String>,
    pub software_version: Option<String>,
    pub network_type: Option<String>,
    pub supports_power: bool,
    pub supports_volume: bool,
    pub power_on: bool,
    pub playback: String,
    pub active_app: Option<RokuApp>,
    pub apps: Vec<RokuApp>,
    pub position_seconds: Option<u64>,
    pub duration_seconds: Option<u64>,
}

pub async fn discover(search_seconds: u64) -> Result<Vec<RokuDevice>> {
    discovery::discover(search_seconds).await
}

pub async fn observe(
    config: &RokuConfig,
    device: &RokuDevice,
) -> Result<(RokuSnapshot, Vec<ObservedCapability>)> {
    let snapshot = client::observe(&client::client(config.timeout_seconds)?, device).await?;
    let observations = state::observations(&snapshot);
    Ok((snapshot, observations))
}

pub async fn command(
    config: &RokuConfig,
    device: &RokuDevice,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let http = client::client(config.timeout_seconds)?;
    let snapshot = client::observe(&http, device).await?;
    commands::execute(&http, device, &snapshot, kind, value).await
}

pub fn address(id: &str) -> String {
    format!("roku:{}", id.trim().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_stable_and_protocol_scoped() {
        assert_eq!(address("ROKU-123"), "roku:roku-123");
    }
}
