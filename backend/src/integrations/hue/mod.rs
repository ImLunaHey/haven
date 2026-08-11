use crate::{
    config::{HueBridgeConfig, HueConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod client;
mod commands;
mod discovery;
mod state;

pub use client::{HueClient, HueRegistration};
pub use discovery::{DiscoveredBridge, discover};
pub use state::ComponentBatch;

#[derive(Debug, Clone)]
pub struct HueSnapshot {
    pub resources: Vec<serde_json::Value>,
}

pub struct Observation {
    pub batches: Vec<ComponentBatch>,
    pub snapshot: HueSnapshot,
}

pub async fn observe(client: &HueClient, bridge: &HueBridgeConfig) -> Result<Observation> {
    let snapshot = client.snapshot().await?;
    Ok(observe_snapshot(bridge, snapshot))
}

pub fn observe_snapshot(bridge: &HueBridgeConfig, snapshot: HueSnapshot) -> Observation {
    Observation {
        batches: state::map(&bridge.id, &bridge.name, &snapshot),
        snapshot,
    }
}

pub async fn command(
    client: &HueClient,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let snapshot = client.snapshot().await?;
    let (resource_type, resource_id, payload) =
        commands::encode(&snapshot, component, kind, value)?;
    client.update(resource_type, &resource_id, &payload).await
}

pub fn address(bridge_id: &str, component: &str) -> String {
    format!("hue:{bridge_id}:{component}")
}

pub fn parse_address(address: &str) -> Result<(&str, &str)> {
    let remainder = address
        .strip_prefix("hue:")
        .ok_or_else(|| anyhow::anyhow!("not a Hue address"))?;
    remainder
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("Hue address has no component"))
}

pub fn client(bridge: &HueBridgeConfig, config: &HueConfig) -> Result<HueClient> {
    HueClient::new(bridge, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_addresses_are_stable() {
        let address = address("home", "device:abc");
        assert_eq!(
            parse_address(&address).expect("address"),
            ("home", "device:abc")
        );
    }
}
