use crate::{
    config::{WizConfig, WizDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod client;
mod color;
mod commands;
mod discovery;
mod state;

pub use client::WizClient;
pub use state::ComponentBatch;

pub async fn discover(config: &WizConfig) -> Result<Vec<WizDeviceConfig>> {
    discovery::discover(config.broadcast_address, config.search_seconds).await
}

pub struct Observation {
    pub model: Option<String>,
    pub version: Option<String>,
    pub batch: ComponentBatch,
    pub pilot: serde_json::Value,
}

pub async fn observe(client: &WizClient, device: &WizDeviceConfig) -> Result<Observation> {
    let pilot = client.get_pilot().await?;
    Ok(Observation {
        model: pilot
            .get("moduleName")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        version: pilot
            .get("fwVersion")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        batch: state::map(&device.id, &device.name, &pilot),
        pilot,
    })
}

pub async fn command(
    client: &WizClient,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let pilot = client.get_pilot().await?;
    let payload = commands::encode(&pilot, kind, value)?;
    client.set_pilot(payload).await
}

pub fn address(id: &str) -> String {
    format!("wiz:{id}:light")
}

pub fn parse_address(address: &str) -> Result<&str> {
    address
        .strip_prefix("wiz:")
        .and_then(|value| value.strip_suffix(":light"))
        .ok_or_else(|| anyhow::anyhow!("not a WiZ light address"))
}

pub fn client(device: &WizDeviceConfig, config: &WizConfig) -> Result<WizClient> {
    WizClient::new(device, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_addresses_are_stable() {
        assert_eq!(
            parse_address(&address("floor-lamp")).expect("address"),
            "floor-lamp"
        );
    }
}
