use crate::{
    config::{LifxConfig, LifxDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

mod button_config;
mod client;
mod codec;
mod commands;
mod device;
mod discovery;
mod effects;
mod hev;
mod hsbk;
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
        let (label, relays, buttons) = tokio::join!(
            client.label(),
            client.relay_states(device.relay_count),
            async {
                if profile.features.buttons {
                    client.button_configuration().await.map(Some)
                } else {
                    Ok(None)
                }
            }
        );
        let label = label?;
        let mut observations = relays?
            .into_iter()
            .map(relay::observation)
            .collect::<Vec<_>>();
        if let Some(configuration) = buttons? {
            observations.push(button_config::observation(configuration));
        }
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
    let (state, infrared, hev, buttons) = tokio::join!(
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
        },
        async {
            if profile.features.buttons {
                client.button_configuration().await.map(Some)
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
    if let Some(configuration) = buttons? {
        batch
            .observations
            .push(button_config::observation(configuration));
    }
    if profile.features.multizone {
        let family = effects::Family::MultiZone;
        let (zones, effect) = tokio::join!(
            client.light_zones(profile.features.extended_multizone),
            client.firmware_effect(family)
        );
        batch.observations.push(multizone::observation(zones?));
        batch
            .observations
            .push(effects::observation(effect?, family));
    }
    if profile.features.matrix {
        let family = effects::Family::tile(&profile).expect("matrix effect family");
        let (matrix, effect) = tokio::join!(client.light_matrix(), client.firmware_effect(family));
        batch.observations.push(matrix::observation(matrix?));
        batch
            .observations
            .push(effects::observation(effect?, family));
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
    if *kind == CapabilityKind::ButtonConfiguration {
        anyhow::ensure!(
            profile.features.buttons,
            "LIFX product does not support button configuration"
        );
        return client
            .send_command(commands::Command::ButtonConfiguration(
                button_config::command(value)?,
            ))
            .await;
    }
    if *kind == CapabilityKind::LightingEffect {
        let family = effects::Family::from_profile(&profile)
            .ok_or_else(|| anyhow::anyhow!("LIFX product has no firmware effects"))?;
        let CapabilityValue::LightingEffect(effect) = value else {
            anyhow::bail!("firmware effect must be typed effect data")
        };
        let (message_type, payload) = effects::command(family, effect)?;
        return client
            .send_command(commands::Command::FirmwareEffect {
                message_type,
                payload,
            })
            .await;
    }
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
