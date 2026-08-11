use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result};
use std::net::IpAddr;

mod client;
mod commands;
mod discovery;
mod state;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleCastDevice {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub host: IpAddr,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CastSnapshot {
    pub playback: String,
    pub volume_percent: f64,
    pub muted: bool,
    pub source: Option<String>,
    pub position_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    pub application: Option<String>,
    pub now_playing: Option<String>,
}

pub async fn discover(search_seconds: u64) -> Result<Vec<GoogleCastDevice>> {
    discovery::discover(search_seconds).await
}

pub async fn observe(device: &GoogleCastDevice) -> Result<Vec<ObservedCapability>> {
    let device = device.clone();
    let snapshot = tokio::task::spawn_blocking(move || client::status(&device))
        .await
        .context("Google Cast status task failed")??;
    Ok(state::observations(&snapshot))
}

pub async fn command(
    device: &GoogleCastDevice,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let device = device.clone();
    let kind = kind.clone();
    let value = value.clone();
    tokio::task::spawn_blocking(move || commands::execute(&device, &kind, &value))
        .await
        .context("Google Cast command task failed")?
}

pub fn address(id: &str) -> String {
    format!("cast:{}", id.trim().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_identity_is_stable_and_protocol_specific() {
        assert_eq!(address("AA11BB22"), "cast:aa11bb22");
    }
}
