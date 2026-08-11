use crate::{
    config::{WledConfig, WledDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod client;
mod color;
mod commands;
mod state;

pub use client::WledClient;
pub use state::ComponentBatch;

#[derive(Debug, Clone)]
pub struct WledSnapshot {
    pub state: serde_json::Value,
    pub info: serde_json::Value,
    pub effects: Vec<String>,
    pub palettes: Vec<String>,
    pub presets: Vec<(i64, String)>,
}

pub struct Observation {
    pub model: Option<String>,
    pub version: Option<String>,
    pub batches: Vec<ComponentBatch>,
    pub snapshot: WledSnapshot,
}

pub async fn observe(client: &WledClient, configured: &WledDeviceConfig) -> Result<Observation> {
    let snapshot = client.snapshot().await?;
    Ok(observe_snapshot(configured, snapshot))
}

pub fn observe_snapshot(configured: &WledDeviceConfig, snapshot: WledSnapshot) -> Observation {
    let model = snapshot
        .info
        .pointer("/arch")
        .and_then(serde_json::Value::as_str)
        .map(|arch| format!("WLED {arch}"))
        .or_else(|| Some("WLED controller".into()));
    let version = snapshot
        .info
        .pointer("/ver")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let batches = state::map(&configured.id, &configured.name, &snapshot);
    Observation {
        model,
        version,
        batches,
        snapshot,
    }
}

pub async fn command(
    client: &WledClient,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let snapshot = client.snapshot().await?;
    let payload = commands::encode(&snapshot, component, kind, value)?;
    client.update(&payload).await
}

pub fn address(configured_id: &str, component: &str) -> String {
    format!("wled:{configured_id}:{component}")
}

pub fn parse_address(address: &str) -> Result<(&str, &str)> {
    let remainder = address
        .strip_prefix("wled:")
        .ok_or_else(|| anyhow::anyhow!("not a WLED address"))?;
    remainder
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("WLED address has no component"))
}

pub fn client(device: &WledDeviceConfig, config: &WledConfig) -> Result<WledClient> {
    WledClient::new(device, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_addresses_are_stable() {
        let address = address("tv", "segment:2");
        assert_eq!(
            parse_address(&address).expect("address"),
            ("tv", "segment:2")
        );
    }
}
