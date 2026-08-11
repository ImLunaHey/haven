use crate::{config::ShellyDeviceConfig, domain::CapabilityKind};
use anyhow::{Context, Result};
use serde_json::Value;

mod client;
mod coiot;
mod commands;
mod components;
mod discovery;
mod gen1;
mod models;
mod rpc;
mod websocket;

pub use client::ShellyClient;
pub use coiot::{CoIoTNotification, supervise_coiot};
pub use components::ComponentBatch;
pub use discovery::discover;
pub use models::ShellyCandidate;
pub use websocket::{Notification, supervise_notifications};

pub fn notification_batches(
    configured_id: &str,
    device_name: &str,
    status: &Value,
) -> Vec<ComponentBatch> {
    components::map_components(configured_id, device_name, status, &Value::Null)
}

#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub model: String,
    pub r#gen: u8,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub ver: String,
    #[serde(default)]
    pub auth_en: bool,
}

pub async fn observe(
    client: &ShellyClient,
    configured: &ShellyDeviceConfig,
) -> Result<(DeviceInfo, Vec<ComponentBatch>)> {
    client.observe(configured).await
}

pub async fn command(
    client: &ShellyClient,
    component: &str,
    kind: &CapabilityKind,
    value: &crate::domain::CapabilityValue,
) -> Result<()> {
    client.command(component, kind, value).await
}

pub fn address(configured_id: &str, component: &str) -> String {
    format!("shelly:{configured_id}:{component}")
}

pub fn parse_address(address: &str) -> Result<(&str, &str)> {
    let remainder = address
        .strip_prefix("shelly:")
        .context("not a Shelly address")?;
    remainder
        .split_once(':')
        .context("Shelly address has no component")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_preserve_configured_device_and_component() {
        let address = address("kitchen-relay", "switch:1");
        assert_eq!(
            parse_address(&address).expect("address"),
            ("kitchen-relay", "switch:1")
        );
    }
}
