use std::{
    collections::{BTreeSet, HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};

use apis_saltans_coordinator::{Attributes, Coordinator, Endpoints};
use apis_saltans_hw::core;
use chrono::Utc;
use tokio::sync::RwLock;

use super::{ZigbeeQuirk, ZigbeeService, ZigbeeTarget, attributes, quirks, reporting};
use crate::integrations::DiscoveredDevice;

struct DeviceTopology {
    endpoints: HashMap<u16, core::Endpoint>,
    clusters: BTreeSet<u16>,
    ota_endpoint: Option<core::Endpoint>,
}

pub(super) async fn interview(
    coordinator: &Coordinator,
    address: core::FullAddress,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) {
    let Some(topology) = discover_topology(coordinator, address).await else {
        return;
    };
    let (manufacturer, model) =
        read_basic_identity(coordinator, address, &topology.endpoints).await;
    let quirk = quirks::detect(manufacturer.as_deref(), model.as_deref());
    let platform_address = platform_address(address);
    register_target(service, platform_address.clone(), address, &topology, quirk).await;
    let discovered = discovered_device(
        platform_address,
        address,
        manufacturer,
        model,
        &topology.clusters,
    );
    let discovered_count = update_discoveries(discoveries, discovered).await;
    service
        .update(|status| {
            status.discovered_devices = discovered_count;
            status.detail = "A Zigbee device joined and is ready to be assigned to a room.".into();
        })
        .await;

    let reporting_coordinator = coordinator.clone();
    tokio::spawn(async move {
        reporting::configure(
            &reporting_coordinator,
            address,
            topology.endpoints,
            topology.clusters,
            quirk,
        )
        .await;
    });
}

async fn discover_topology(
    coordinator: &Coordinator,
    address: core::FullAddress,
) -> Option<DeviceTopology> {
    let descriptors = coordinator
        .descriptors(address.short_id())
        .await
        .map_err(|error| {
            tracing::warn!(%address, %error, "could not interview joined Zigbee device");
        })
        .ok()?;
    let valid = descriptors
        .values()
        .filter_map(|descriptor| descriptor.as_ref().ok())
        .flatten()
        .collect::<Vec<_>>();
    let endpoints = valid
        .iter()
        .flat_map(|descriptor| {
            descriptor
                .input_clusters()
                .iter()
                .map(move |cluster| (*cluster, descriptor.endpoint()))
        })
        .collect();
    let clusters = valid
        .iter()
        .flat_map(|descriptor| descriptor.input_clusters().iter().copied())
        .collect();
    let ota_endpoint = valid
        .iter()
        .find(|descriptor| descriptor.output_clusters().contains(&0x0019))
        .map(|descriptor| descriptor.endpoint());
    Some(DeviceTopology {
        endpoints,
        clusters,
        ota_endpoint,
    })
}

async fn register_target(
    service: &ZigbeeService,
    platform_address: String,
    address: core::FullAddress,
    topology: &DeviceTopology,
    quirk: Option<ZigbeeQuirk>,
) {
    service.targets.write().await.insert(
        platform_address,
        ZigbeeTarget {
            address,
            endpoints: topology.endpoints.clone(),
            ota_endpoint: topology.ota_endpoint,
            quirk,
        },
    );
}

fn discovered_device(
    address: String,
    native_address: core::FullAddress,
    manufacturer: Option<String>,
    model: Option<String>,
    clusters: &BTreeSet<u16>,
) -> DiscoveredDevice {
    DiscoveredDevice {
        address,
        name: model
            .clone()
            .unwrap_or_else(|| default_device_name(native_address)),
        protocol: "zigbee".into(),
        manufacturer,
        model,
        last_seen: Utc::now(),
        rssi: None,
        observations: clusters
            .iter()
            .copied()
            .filter_map(attributes::seed_capability)
            .collect(),
        scope: crate::integrations::DiscoveryScope::Room,
        provider: None,
    }
}

async fn update_discoveries(
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    discovered: DiscoveredDevice,
) -> usize {
    let mut devices = discoveries.write().await;
    devices.retain(|candidate| candidate.address != discovered.address);
    devices.push_front(discovered);
    devices
        .iter()
        .filter(|device| device.protocol == "zigbee")
        .count()
}

pub(super) fn platform_address(address: core::FullAddress) -> String {
    format!("zigbee:{}", address.ieee_address())
}

pub(super) async fn platform_address_for_short(
    service: &ZigbeeService,
    short_id: core::short_id::Device,
) -> Option<String> {
    service
        .targets
        .read()
        .await
        .iter()
        .find_map(|(address, target)| {
            (target.address.short_id() == short_id).then(|| address.clone())
        })
}

pub(super) async fn forget(
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    address: core::FullAddress,
) -> String {
    let platform_address = platform_address(address);
    service.targets.write().await.remove(&platform_address);
    let discovered_count = {
        let mut devices = discoveries.write().await;
        devices.retain(|candidate| candidate.address != platform_address);
        devices
            .iter()
            .filter(|device| device.protocol == "zigbee")
            .count()
    };
    service
        .update(|status| {
            status.discovered_devices = discovered_count;
            status.detail = "A Zigbee device left the network.".into();
        })
        .await;
    platform_address
}

fn default_device_name(address: core::FullAddress) -> String {
    let suffix = address
        .ieee_address()
        .to_string()
        .replace(':', "")
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    format!("Zigbee device {suffix}")
}

async fn read_basic_identity(
    coordinator: &Coordinator,
    address: core::FullAddress,
    endpoints: &HashMap<u16, core::Endpoint>,
) -> (Option<String>, Option<String>) {
    let Some(endpoint) = endpoints.get(&0x0000).copied() else {
        return (None, None);
    };
    let Some(source) = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(1))
    else {
        return (None, None);
    };
    let device = core::destination::Device::new(address.short_id(), endpoint);
    let Ok(Ok(attributes)) = tokio::time::timeout(
        Duration::from_secs(5),
        coordinator.read(
            device,
            source,
            [
                apis_saltans_zcl::basic::Id::ManufacturerName,
                apis_saltans_zcl::basic::Id::ModelIdentifier,
            ],
        ),
    )
    .await
    else {
        return (None, None);
    };
    identity_values(attributes.into_vec().into_iter().flatten())
}

fn identity_values(
    attributes: impl Iterator<Item = apis_saltans_zcl::basic::Readable>,
) -> (Option<String>, Option<String>) {
    let mut manufacturer = None;
    let mut model = None;
    for attribute in attributes {
        match attribute {
            apis_saltans_zcl::basic::Readable::ManufacturerName(value) => {
                manufacturer = clean_string(value.try_as_str().ok());
            }
            apis_saltans_zcl::basic::Readable::ModelIdentifier(value) => {
                model = clean_string(value.try_as_str().ok());
            }
            _ => {}
        }
    }
    (manufacturer, model)
}

fn clean_string(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_device_identity_values() {
        assert_eq!(clean_string(Some("  IKEA  ")).as_deref(), Some("IKEA"));
        assert_eq!(clean_string(Some("  ")), None);
        assert_eq!(clean_string(None), None);
    }

    #[test]
    fn platform_addresses_are_stable_across_short_address_changes() {
        let ieee = core::IeeeAddress::new(0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77);
        let first = core::FullAddress::new(
            ieee,
            core::short_id::Device::new(0x1234).expect("allocated address"),
        );
        let rejoined = core::FullAddress::new(
            ieee,
            core::short_id::Device::new(0x5678).expect("allocated address"),
        );

        assert_eq!(platform_address(first), platform_address(rejoined));
        assert_eq!(platform_address(first), "zigbee:00:11:22:33:44:55:66:77");
    }
}
