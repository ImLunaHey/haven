use crate::{
    config::UpnpConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::Result;
use std::collections::HashMap;

mod connection;
mod connection_lifecycle;
mod content;
mod description;
mod didl;
mod eventing;
mod http;
mod igd;
mod media;
mod renderer_state;
mod scpd;
mod soap;
mod ssdp;

pub(crate) use connection_lifecycle::DlnaConnection;
pub use description::{Service, UpnpDevice};
pub use eventing::{
    EventLease, EventNotification, renew as renew_events, subscribe as subscribe_events,
    unsubscribe as unsubscribe_events, validate_notification,
};
pub(crate) use igd::{add_mapping, delete_mapping, describe_gateway};

pub fn media_server(device: &UpnpDevice) -> Option<crate::DlnaServer> {
    content::server(device)
}

pub async fn media_server_capabilities(
    client: &reqwest::Client,
    device: &UpnpDevice,
    server: &mut crate::DlnaServer,
) {
    content::server_capabilities(client, device, server).await;
}

pub async fn browse_media_server(
    client: &reqwest::Client,
    device: &UpnpDevice,
    object_id: &str,
    start: u32,
    count: u32,
    search: Option<&str>,
    sort: crate::DlnaSortOrder,
) -> Result<crate::DlnaBrowseResult> {
    content::browse(client, device, object_id, start, count, search, sort).await
}

pub(crate) async fn resolve_media_object(
    client: &reqwest::Client,
    server: &UpnpDevice,
    object_id: &str,
) -> Result<crate::DlnaObject> {
    content::metadata(client, server, object_id).await
}

pub(crate) async fn play_media_object(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    object: crate::DlnaObject,
    previous: Option<DlnaConnection>,
) -> Result<(crate::DlnaPlaybackSelection, Option<DlnaConnection>)> {
    media::play_object(client, renderer, object, previous).await
}

pub(crate) async fn complete_media_connection(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    connection: DlnaConnection,
) -> Result<()> {
    connection_lifecycle::complete(client, renderer, connection).await
}

pub async fn discover(config: &UpnpConfig) -> Result<Vec<UpnpDevice>> {
    let responses = ssdp::search(config.search_seconds).await?;
    let client = http::client(config.timeout_seconds)?;
    let mut devices = HashMap::new();
    for response in responses.into_iter().take(64) {
        match description::fetch(&client, &response.location, response.source).await {
            Ok(device) => {
                devices.entry(device.udn.clone()).or_insert(device);
            }
            Err(error) => {
                tracing::debug!(location = %response.location, %error, "UPnP description rejected")
            }
        }
    }
    Ok(devices.into_values().collect())
}

pub fn client(config: &UpnpConfig) -> Result<reqwest::Client> {
    http::client(config.timeout_seconds)
}

pub(crate) async fn soap_action(
    client: &reqwest::Client,
    service: &Service,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<HashMap<String, String>> {
    soap::action(client, service, action, arguments).await
}

pub(crate) fn parse_didl(xml: &str) -> Result<Vec<crate::DlnaObject>> {
    didl::parse(xml)
}

pub async fn observe(client: &reqwest::Client, device: &UpnpDevice) -> Vec<ObservedCapability> {
    let mut observations = vec![observation(
        "Available",
        CapabilityKind::Connectivity,
        CapabilityValue::Boolean(true),
        None,
    )];
    if !device.device_type.is_empty() {
        observations.push(observation(
            "Device type",
            CapabilityKind::Text,
            CapabilityValue::Text(device.device_type.clone()),
            None,
        ));
    }
    if let Some(service) = device.connection_service() {
        add_connection_observations(client, service, &mut observations).await;
    }
    if let Some(service) = device.common_interface_service() {
        add_interface_observations(client, service, &mut observations).await;
    }
    if let Some(service) = device.av_transport_service() {
        renderer_state::observe_transport(client, service, &mut observations).await;
    }
    if let Some(service) = device.rendering_control_service() {
        renderer_state::observe_rendering(client, service, &mut observations).await;
    }
    observations
}

pub(crate) async fn command(
    client: &reqwest::Client,
    device: &UpnpDevice,
    kind: &CapabilityKind,
    value: &CapabilityValue,
    connection: Option<&DlnaConnection>,
) -> Result<()> {
    media::command(client, device, kind, value, connection).await
}

async fn add_connection_observations(
    client: &reqwest::Client,
    service: &Service,
    output: &mut Vec<ObservedCapability>,
) {
    if let Ok(values) = soap::action(client, service, "GetStatusInfo", &[]).await {
        if let Some(status) = values.get("NewConnectionStatus") {
            output.push(observation(
                "WAN status",
                CapabilityKind::Connectivity,
                CapabilityValue::Boolean(status.eq_ignore_ascii_case("connected")),
                None,
            ));
        }
        push_number(
            output,
            &values,
            "NewUptime",
            "WAN uptime",
            CapabilityKind::Uptime,
            "s",
        );
    }
    if let Ok(values) = soap::action(client, service, "GetExternalIPAddress", &[]).await
        && let Some(address) = values.get("NewExternalIPAddress")
        && !address.is_empty()
    {
        output.push(observation(
            "External address",
            CapabilityKind::Text,
            CapabilityValue::Text(address.clone()),
            None,
        ));
    }
}

async fn add_interface_observations(
    client: &reqwest::Client,
    service: &Service,
    output: &mut Vec<ObservedCapability>,
) {
    if let Ok(values) = soap::action(client, service, "GetCommonLinkProperties", &[]).await {
        push_number(
            output,
            &values,
            "NewLayer1UpstreamMaxBitRate",
            "Maximum upload rate",
            CapabilityKind::DataRate,
            "bit/s",
        );
        push_number(
            output,
            &values,
            "NewLayer1DownstreamMaxBitRate",
            "Maximum download rate",
            CapabilityKind::DataRate,
            "bit/s",
        );
        if let Some(access) = values.get("NewWANAccessType") {
            output.push(observation(
                "WAN access",
                CapabilityKind::Text,
                CapabilityValue::Text(access.clone()),
                None,
            ));
        }
    }
    for (action, field, name, kind, unit) in [
        (
            "GetTotalBytesSent",
            "NewTotalBytesSent",
            "Bytes sent",
            CapabilityKind::DataSize,
            "B",
        ),
        (
            "GetTotalBytesReceived",
            "NewTotalBytesReceived",
            "Bytes received",
            CapabilityKind::DataSize,
            "B",
        ),
        (
            "GetTotalPacketsSent",
            "NewTotalPacketsSent",
            "Packets sent",
            CapabilityKind::Count,
            "packets",
        ),
        (
            "GetTotalPacketsReceived",
            "NewTotalPacketsReceived",
            "Packets received",
            CapabilityKind::Count,
            "packets",
        ),
    ] {
        if let Ok(values) = soap::action(client, service, action, &[]).await {
            push_number(output, &values, field, name, kind, unit);
        }
    }
}

pub(super) fn push_number(
    output: &mut Vec<ObservedCapability>,
    values: &HashMap<String, String>,
    field: &str,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
) {
    if let Some(value) = values
        .get(field)
        .and_then(|value| value.parse::<f64>().ok())
        && value.is_finite()
    {
        output.push(observation(
            name,
            kind,
            CapabilityValue::Number(value),
            Some(unit),
        ));
    }
}

pub(super) fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable: false,
        options: Vec::new(),
    }
}

pub fn address(udn: &str) -> String {
    format!("upnp:{}", udn.trim().trim_start_matches("uuid:"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_uuid_addresses() {
        assert_eq!(address("uuid:gateway-1"), "upnp:gateway-1");
    }
}
