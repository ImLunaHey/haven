use crate::{
    config::{LifxConfig, LifxDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod client;
mod codec;
mod commands;
mod device;
mod discovery;
mod hev;
mod matrix;
mod multizone;
mod product_registry;
mod relay;
mod state;

pub use client::LifxClient;
pub use state::{ComponentBatch, LightState};

pub async fn discover(config: &LifxConfig) -> Result<Vec<LifxDeviceConfig>> {
    discovery::discover(config.broadcast_address, config.search_seconds).await
}

pub struct Observation {
    pub batch: ComponentBatch,
    pub profile: device::DeviceProfile,
}

pub async fn observe(client: &LifxClient, device: &LifxDeviceConfig) -> Result<Observation> {
    let profile = client.device_profile().await?;
    if profile.features.relays {
        let (label, relays) = tokio::join!(client.label(), client.relay_states(device.relay_count));
        let label = label?;
        let mut observations = relays?
            .into_iter()
            .map(relay::observation)
            .collect::<Vec<_>>();
        observations.extend(profile.observations());
        return Ok(Observation {
            batch: ComponentBatch {
                address: address(&device.id),
                name: if label.is_empty() {
                    device.name.clone()
                } else {
                    label
                },
                observations,
            },
            profile,
        });
    }
    let (state, infrared, hev) = tokio::join!(
        client.light_state(),
        async {
            if profile.features.infrared {
                client.infrared_state().await
            } else {
                Ok(None)
            }
        },
        async {
            if profile.features.hev {
                client.hev_status().await
            } else {
                Ok(None)
            }
        }
    );
    let state = state?;
    let mut batch = state::map(
        &device.id,
        &device.name,
        &state,
        infrared.unwrap_or(None),
        hev.unwrap_or(None).as_ref(),
    );
    batch.observations.extend(profile.observations());
    if profile.features.multizone {
        let zones = client
            .light_zones(profile.features.extended_multizone)
            .await?;
        batch.observations.push(multizone::observation(zones));
    }
    if profile.features.matrix {
        batch
            .observations
            .push(matrix::observation(client.light_matrix().await?));
    }
    Ok(Observation { batch, profile })
}

pub async fn command(
    client: &LifxClient,
    capability_name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let profile = client.device_profile().await?;
    if *kind == CapabilityKind::SwitchChannel {
        anyhow::ensure!(
            profile.features.relays,
            "LIFX product does not support relays"
        );
        return client
            .send_command(commands::Command::Relay(relay::command(
                relay::index_from_name(capability_name)?,
                value,
            )?))
            .await;
    }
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
    let command = commands::encode(
        &state,
        hev.as_ref(),
        profile.features.extended_multizone,
        kind,
        value,
        client.transition_ms(),
    )?;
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
