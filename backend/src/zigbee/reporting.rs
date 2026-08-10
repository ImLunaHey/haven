use std::{
    collections::{BTreeSet, HashMap},
    time::Duration,
};

use apis_saltans_coordinator::{Binding, Coordinator, LocalNode, Zcl};
use apis_saltans_hw::{core, zdp};
use bytes::Bytes;

use super::ZigbeeQuirk;

const CONFIGURE_REPORTING_COMMAND_ID: u8 = 0x06;
const HOME_AUTOMATION_PROFILE_ID: u16 = 0x0104;
const COORDINATOR_ENDPOINT: u8 = 1;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ReportingSpec {
    pub(super) cluster: u16,
    pub(super) attribute: u16,
    data_type: u8,
    minimum_interval: u16,
    maximum_interval: u16,
    reportable_change: &'static [u8],
}

const fn spec(
    cluster: u16,
    attribute: u16,
    data_type: u8,
    minimum_interval: u16,
    maximum_interval: u16,
    reportable_change: &'static [u8],
) -> ReportingSpec {
    ReportingSpec {
        cluster,
        attribute,
        data_type,
        minimum_interval,
        maximum_interval,
        reportable_change,
    }
}

const SPECS: &[ReportingSpec] = &[
    spec(0x0001, 0x0021, 0x20, 30, 21_600, &[2]),
    spec(0x0006, 0x0000, 0x10, 0, 300, &[]),
    spec(0x0008, 0x0000, 0x20, 1, 300, &[1]),
    spec(0x0300, 0x0007, 0x21, 5, 300, &[1, 0]),
    spec(0x0400, 0x0000, 0x21, 5, 600, &[1, 0]),
    spec(0x0402, 0x0000, 0x29, 30, 600, &[10, 0]),
    spec(0x0403, 0x0000, 0x29, 30, 600, &[1, 0]),
    spec(0x0405, 0x0000, 0x21, 30, 600, &[100, 0]),
    spec(0x0406, 0x0000, 0x18, 0, 300, &[]),
    spec(0x0500, 0x0002, 0x19, 0, 300, &[]),
    spec(0x0702, 0x0000, 0x25, 5, 300, &[1, 0, 0, 0, 0, 0]),
    spec(0x0B04, 0x0505, 0x21, 5, 300, &[1, 0]),
    spec(0x0B04, 0x0508, 0x21, 5, 300, &[1, 0]),
    spec(0x0B04, 0x050B, 0x29, 5, 300, &[1, 0]),
];

pub(super) fn specs(clusters: &BTreeSet<u16>, quirk: Option<ZigbeeQuirk>) -> Vec<ReportingSpec> {
    let mut specs = SPECS
        .iter()
        .copied()
        .filter(|spec| clusters.contains(&spec.cluster))
        .collect::<Vec<_>>();
    specs.iter_mut().for_each(|spec| apply_quirk(spec, quirk));
    specs
}

fn apply_quirk(spec: &mut ReportingSpec, quirk: Option<ZigbeeQuirk>) {
    match (quirk, spec.cluster, spec.attribute) {
        (Some(ZigbeeQuirk::Sonoff), 0x0402, 0x0000) => {
            spec.minimum_interval = 10;
            spec.maximum_interval = 300;
            spec.reportable_change = &[5, 0];
        }
        (Some(ZigbeeQuirk::Sonoff), 0x0405, 0x0000) => {
            spec.minimum_interval = 10;
            spec.maximum_interval = 300;
            spec.reportable_change = &[50, 0];
        }
        (Some(ZigbeeQuirk::Ikea), 0x0006, 0x0000) => spec.maximum_interval = 60,
        _ => {}
    }
}

pub(super) fn frame(spec: ReportingSpec) -> apis_saltans_zcl::UnsequencedFrame<Bytes> {
    let mut payload = Vec::with_capacity(8 + spec.reportable_change.len());
    payload.push(0x00);
    payload.extend_from_slice(&spec.attribute.to_le_bytes());
    payload.push(spec.data_type);
    payload.extend_from_slice(&spec.minimum_interval.to_le_bytes());
    payload.extend_from_slice(&spec.maximum_interval.to_le_bytes());
    payload.extend_from_slice(spec.reportable_change);
    apis_saltans_zcl::UnsequencedFrame::new(
        apis_saltans_zcl::UnsequencedHeader::new(
            apis_saltans_zcl::Scope::Global,
            core::Direction::ClientToServer,
            true,
            None,
            CONFIGURE_REPORTING_COMMAND_ID,
        ),
        Bytes::from(payload),
    )
}

pub(super) async fn configure(
    coordinator: &Coordinator,
    address: core::FullAddress,
    endpoints: HashMap<u16, core::Endpoint>,
    clusters: BTreeSet<u16>,
    quirk: Option<ZigbeeQuirk>,
) {
    let Some(coordinator_ieee) = coordinator_identity(coordinator, address).await else {
        return;
    };
    let Some(source) = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(
        COORDINATOR_ENDPOINT,
    )) else {
        tracing::error!("configured Zigbee coordinator endpoint is invalid");
        return;
    };
    let Some(network_address) =
        apis_saltans_hw::aps::apsde::NetworkAddress::new(address.short_id().as_u16())
    else {
        tracing::warn!(%address, "joined Zigbee device has an invalid network address");
        return;
    };
    let destination = zdp::Destination::Extended {
        address: coordinator_ieee,
        endpoint: core::Endpoint::new(COORDINATOR_ENDPOINT),
    };
    let mut bound_clusters = BTreeSet::new();

    for spec in specs(&clusters, quirk) {
        let Some(endpoint) = endpoints.get(&spec.cluster).copied() else {
            continue;
        };
        if bound_clusters.insert((endpoint, spec.cluster))
            && !bind_cluster(coordinator, address, endpoint, spec.cluster, destination).await
        {
            continue;
        }
        if quirk.is_some_and(|quirk| !quirk.configures_reporting()) {
            tracing::debug!(%address, ?quirk, "device quirk uses autonomous attribute reporting");
            continue;
        }
        transmit_configuration(
            coordinator,
            address,
            network_address,
            source,
            endpoint,
            spec,
        )
        .await;
    }
}

async fn coordinator_identity(
    coordinator: &Coordinator,
    address: core::FullAddress,
) -> Option<core::IeeeAddress> {
    match tokio::time::timeout(REQUEST_TIMEOUT, coordinator.get_ieee_address()).await {
        Ok(Ok(address)) => Some(address),
        Ok(Err(error)) => {
            tracing::warn!(%address, %error, "could not read coordinator identity for Zigbee binding");
            None
        }
        Err(_) => {
            tracing::warn!(%address, "timed out reading coordinator identity for Zigbee binding");
            None
        }
    }
}

async fn bind_cluster(
    coordinator: &Coordinator,
    address: core::FullAddress,
    endpoint: core::Endpoint,
    cluster_id: u16,
    destination: zdp::Destination,
) -> bool {
    let Ok(cluster) = core::Cluster::try_from(cluster_id) else {
        tracing::debug!(%address, cluster = cluster_id, "cannot bind an unknown Zigbee cluster");
        return false;
    };
    match tokio::time::timeout(
        REQUEST_TIMEOUT,
        coordinator.bind(address, endpoint, cluster, destination),
    )
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::debug!(
            %address,
            cluster = cluster_id,
            %error,
            "Zigbee device rejected cluster binding"
        ),
        Err(_) => tracing::debug!(
            %address,
            cluster = cluster_id,
            "Zigbee cluster binding timed out"
        ),
    }
    true
}

async fn transmit_configuration(
    coordinator: &Coordinator,
    address: core::FullAddress,
    network_address: apis_saltans_hw::aps::apsde::NetworkAddress,
    source: apis_saltans_hw::aps::apsde::IndividualEndpoint,
    endpoint: core::Endpoint,
    spec: ReportingSpec,
) {
    let request = apis_saltans_hw::aps::apsde::DataRequest::new(
        apis_saltans_hw::aps::apsde::RequestDestination::Network {
            address: network_address,
            endpoint,
        },
        HOME_AUTOMATION_PROFILE_ID,
        spec.cluster,
        source,
        frame(spec),
    )
    .with_tx_options(apis_saltans_hw::TxOptions::ACKNOWLEDGED_TRANSMISSION);
    match tokio::time::timeout(REQUEST_TIMEOUT, coordinator.transmit(request)).await {
        Ok(Ok(())) => tracing::debug!(
            %address,
            cluster = spec.cluster,
            attribute = spec.attribute,
            "configured Zigbee attribute reporting"
        ),
        Ok(Err(error)) => tracing::debug!(
            %address,
            cluster = spec.cluster,
            attribute = spec.attribute,
            %error,
            "Zigbee reporting configuration was not accepted"
        ),
        Err(_) => tracing::debug!(
            %address,
            cluster = spec.cluster,
            attribute = spec.attribute,
            "Zigbee reporting configuration timed out"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_standard_configure_reporting_payloads() {
        let temperature = specs(&BTreeSet::from([0x0402]), None)
            .into_iter()
            .next()
            .expect("temperature reporting spec");
        let frame = frame(temperature);
        assert_eq!(frame.header().command_id(), CONFIGURE_REPORTING_COMMAND_ID);
        assert!(frame.header().control().disable_default_response());
        assert_eq!(
            frame.payload().as_ref(),
            &[0x00, 0x00, 0x00, 0x29, 30, 0, 88, 2, 10, 0]
        );
    }

    #[test]
    fn only_configures_attributes_for_discovered_clusters() {
        let specs = specs(&BTreeSet::from([0x0006, 0x0B04, 0xFFFF]), None);
        assert_eq!(specs.len(), 4);
        assert_eq!(
            specs.iter().filter(|spec| spec.cluster == 0x0B04).count(),
            3
        );
        assert!(specs.iter().all(|spec| spec.cluster != 0xFFFF));
    }

    #[test]
    fn applies_sonoff_thresholds_without_changing_standard_devices() {
        let clusters = BTreeSet::from([0x0402, 0x0405]);
        let standard = specs(&clusters, None);
        let sonoff = specs(&clusters, Some(ZigbeeQuirk::Sonoff));
        assert_eq!(standard[0].minimum_interval, 30);
        assert_eq!(sonoff[0].minimum_interval, 10);
        assert_eq!(sonoff[0].reportable_change, &[5, 0]);
        assert_eq!(sonoff[1].reportable_change, &[50, 0]);
    }
}
