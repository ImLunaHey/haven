use crate::{
    config::{LifxConfig, LifxDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod client;
mod codec;
mod commands;
mod discovery;
mod hev;
mod state;

pub use client::LifxClient;
pub use state::{ComponentBatch, LightState};

pub async fn discover(config: &LifxConfig) -> Result<Vec<LifxDeviceConfig>> {
    discovery::discover(config.broadcast_address, config.search_seconds).await
}

pub struct Observation {
    pub batch: ComponentBatch,
    pub state: LightState,
}

pub async fn observe(client: &LifxClient, device: &LifxDeviceConfig) -> Result<Observation> {
    let (state, infrared, hev) = tokio::join!(
        client.light_state(),
        client.infrared_state(),
        client.hev_status()
    );
    let state = state?;
    Ok(Observation {
        batch: state::map(
            &device.id,
            &device.name,
            &state,
            infrared.unwrap_or(None),
            hev.unwrap_or(None).as_ref(),
        ),
        state,
    })
}

pub async fn command(
    client: &LifxClient,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let state = client.light_state().await?;
    let hev = if matches!(
        kind,
        CapabilityKind::SanitisingCycle
            | CapabilityKind::SanitisingDuration
            | CapabilityKind::SanitisingIndicator
    ) {
        client.hev_status().await?
    } else {
        None
    };
    let command = commands::encode(&state, hev.as_ref(), kind, value, client.transition_ms())?;
    client.send_command(command).await
}

pub fn address(id: &str) -> String {
    format!("lifx:{id}:light")
}
pub fn parse_address(address: &str) -> Result<&str> {
    address
        .strip_prefix("lifx:")
        .and_then(|value| value.strip_suffix(":light"))
        .ok_or_else(|| anyhow::anyhow!("not a LIFX light address"))
}
pub fn client(device: &LifxDeviceConfig, config: &LifxConfig) -> Result<LifxClient> {
    LifxClient::new(device, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn light_addresses_are_stable() {
        assert_eq!(parse_address(&address("desk")).expect("address"), "desk");
    }
}
