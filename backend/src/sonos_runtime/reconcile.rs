use crate::{
    AppState,
    config::SonosConfig,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::{sonos, upnp},
};
use std::collections::{HashMap, HashSet};

pub(super) struct Refresh {
    pub(super) topology: sonos::SonosTopology,
    pub(super) alarms: Vec<sonos::SonosAlarm>,
    pub(super) favorites: Vec<sonos::SonosFavorite>,
    pub(super) healthy: HashSet<String>,
}

pub(super) async fn refresh(
    state: &AppState,
    config: &SonosConfig,
    devices: &[upnp::UpnpDevice],
) -> anyhow::Result<Refresh> {
    let client = upnp::client(&crate::config::UpnpConfig {
        enabled: true,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
    })?;
    let topology = load_topology(&client, devices).await?;
    let by_address = devices
        .iter()
        .filter_map(|device| sonos::address(&device.udn).map(|address| (address, device)))
        .collect::<HashMap<_, _>>();
    let mut healthy = HashSet::new();
    for device in devices {
        let Some(address) = sonos::address(&device.udn) else {
            continue;
        };
        let Some(group) = topology.group_for(&device.udn) else {
            tracing::debug!(player = %address, "Sonos topology omitted discovered player");
            continue;
        };
        let coordinator_address = format!("sonos:{}", group.coordinator);
        let Some(coordinator) = by_address.get(&coordinator_address).copied() else {
            tracing::debug!(player = %address, coordinator = %coordinator_address, "Sonos coordinator was not discovered");
            continue;
        };
        match sonos::observe(&client, device, coordinator, group).await {
            Ok(observations) => {
                ingest_observations_with_metadata(
                    state,
                    &address,
                    &device.name,
                    "sonos",
                    None,
                    device.manufacturer.clone(),
                    device.model.clone(),
                    observations,
                )
                .await;
                healthy.insert(address);
            }
            Err(error) => {
                tracing::debug!(player = %address, %error, "Sonos player state refresh failed");
                ingest_availability(state, &address, false, "sonos").await;
            }
        }
    }
    let alarms = load_alarms(&client, devices, &topology).await;
    let favorites = load_favorites(&client, devices, &topology).await;
    Ok(Refresh {
        topology,
        alarms,
        favorites,
        healthy,
    })
}

async fn load_topology(
    client: &reqwest::Client,
    devices: &[upnp::UpnpDevice],
) -> anyhow::Result<sonos::SonosTopology> {
    let mut last_error = None;
    for device in devices {
        match sonos::topology(client, device).await {
            Ok(topology) => return Ok(topology),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("no Sonos players were discovered")))
}

async fn load_alarms(
    client: &reqwest::Client,
    devices: &[upnp::UpnpDevice],
    topology: &sonos::SonosTopology,
) -> Vec<sonos::SonosAlarm> {
    for device in preferred_players(devices, topology) {
        if let Ok(alarms) = sonos::list_alarms(client, device).await {
            return alarms;
        }
    }
    Vec::new()
}

async fn load_favorites(
    client: &reqwest::Client,
    devices: &[upnp::UpnpDevice],
    topology: &sonos::SonosTopology,
) -> Vec<sonos::SonosFavorite> {
    for device in preferred_players(devices, topology) {
        if let Ok(favorites) = sonos::list_favorites(client, device).await {
            return favorites;
        }
    }
    Vec::new()
}

fn preferred_players<'a>(
    devices: &'a [upnp::UpnpDevice],
    topology: &'a sonos::SonosTopology,
) -> impl Iterator<Item = &'a upnp::UpnpDevice> {
    let preferred = topology
        .groups
        .first()
        .map(|group| format!("sonos:{}", group.coordinator));
    devices
        .iter()
        .filter(move |device| {
            preferred
                .as_deref()
                .is_none_or(|address| sonos::address(&device.udn).as_deref() == Some(address))
        })
        .chain(devices.iter())
}

pub(super) async fn mark_missing(
    state: &AppState,
    known: &HashSet<String>,
    seen: &HashSet<String>,
) {
    for address in known.difference(seen) {
        ingest_availability(state, address, false, "sonos").await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_index_uses_protocol_scoped_identity() {
        assert_eq!(
            sonos::address("uuid:RINCON_A01400"),
            Some("sonos:RINCON_A01400".into())
        );
    }
}
