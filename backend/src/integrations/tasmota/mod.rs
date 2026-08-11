use crate::config::{TasmotaConfig, TasmotaDeviceConfig};
use anyhow::Result;

mod client;
mod commands;
mod components;

pub use client::TasmotaClient;
pub use components::ComponentBatch;

pub struct Observation {
    pub model: Option<String>,
    pub version: Option<String>,
    pub batches: Vec<ComponentBatch>,
}

pub async fn observe(
    client: &TasmotaClient,
    configured: &TasmotaDeviceConfig,
) -> Result<Observation> {
    let status = client.call("Status 0").await?;
    Ok(Observation {
        model: status
            .pointer("/Status/ModuleName")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        version: status
            .pointer("/StatusFWR/Version")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        batches: components::map(&configured.id, &configured.name, &status),
    })
}

pub async fn command(
    client: &TasmotaClient,
    component: &str,
    kind: &crate::domain::CapabilityKind,
    value: &crate::domain::CapabilityValue,
) -> Result<()> {
    let command = commands::encode(component, kind, value)?;
    client.call(&command).await?;
    Ok(())
}

pub fn address(configured_id: &str, component: &str) -> String {
    format!("tasmota:{configured_id}:{component}")
}

pub fn parse_address(address: &str) -> Result<(&str, &str)> {
    let remainder = address
        .strip_prefix("tasmota:")
        .ok_or_else(|| anyhow::anyhow!("not a Tasmota address"))?;
    remainder
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("Tasmota address has no component"))
}

pub fn client(device: &TasmotaDeviceConfig, config: &TasmotaConfig) -> Result<TasmotaClient> {
    TasmotaClient::new(device, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_addresses_are_stable() {
        let address = address("laundry-plug", "power:0");
        assert_eq!(
            parse_address(&address).expect("address"),
            ("laundry-plug", "power:0")
        );
    }
}
