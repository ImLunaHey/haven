use crate::{config::ShellyDeviceConfig, domain::CapabilityKind};
use anyhow::{Context, Result};
use serde_json::Value;

mod commands;
mod components;
mod rpc;
mod websocket;

pub use components::ComponentBatch;
pub use rpc::ShellyClient;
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
    let info = client
        .call("Shelly.GetDeviceInfo", Value::Null)
        .await
        .context("Shelly.GetDeviceInfo failed")?;
    let info: DeviceInfo = serde_json::from_value(info).context("invalid Shelly device info")?;
    anyhow::ensure!(
        info.r#gen >= 2,
        "Shelly Gen{} is not an RPC device",
        info.r#gen
    );
    let status = client
        .call("Shelly.GetStatus", Value::Null)
        .await
        .context("Shelly.GetStatus failed")?;
    let config = client
        .call("Shelly.GetConfig", Value::Null)
        .await
        .context("Shelly.GetConfig failed")?;
    Ok((
        info,
        components::map_components(&configured.id, &configured.name, &status, &config),
    ))
}

pub async fn command(
    client: &ShellyClient,
    component: &str,
    kind: &CapabilityKind,
    value: &crate::domain::CapabilityValue,
) -> Result<()> {
    commands::execute(client, component, kind, value).await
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
