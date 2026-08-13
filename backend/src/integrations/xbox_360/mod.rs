use crate::{
    domain::{CapabilityKind, CapabilityValue, NetworkClient},
    integrations::ObservedCapability,
};
use std::net::IpAddr;

mod lease;
mod nhed;

pub(crate) use lease::PresenceLeases;
pub(crate) use nhed::{Announcement, Presence, bind_listener, parse_announcement};

pub(crate) fn address(device_id: &str) -> String {
    format!("xbox_360:{}", device_id.trim().to_ascii_lowercase())
}

pub(crate) fn observations(
    presence: &Presence,
    network_client: Option<&NetworkClient>,
) -> Vec<ObservedCapability> {
    let mut output = vec![
        observed(
            "Console active",
            CapabilityKind::Running,
            CapabilityValue::Boolean(true),
        ),
        observed(
            "Dashboard version",
            CapabilityKind::SettingsRevision,
            CapabilityValue::Text(presence.firmware_version.clone()),
        ),
        observed(
            "Network address",
            CapabilityKind::Text,
            CapabilityValue::Text(presence.source_ip.to_string()),
        ),
    ];
    if let Some(client) = network_client {
        output.push(observed(
            "Network connection",
            CapabilityKind::Text,
            CapabilityValue::Text(client.connection.clone()),
        ));
        if let Some(network) = &client.network {
            output.push(observed(
                "Network",
                CapabilityKind::Text,
                CapabilityValue::Text(network.clone()),
            ));
        }
        if let Some(connected_to) = &client.connected_to {
            output.push(observed(
                "Connected through",
                CapabilityKind::Text,
                CapabilityValue::Text(connected_to.clone()),
            ));
        }
    }
    output
}

pub(crate) fn matching_network_client(
    source_ip: IpAddr,
    clients: &[NetworkClient],
) -> Option<&NetworkClient> {
    clients.iter().find(|client| {
        client
            .ip_address
            .as_deref()
            .is_some_and(|address| address.parse::<IpAddr>().ok() == Some(source_ip))
    })
}

fn observed(name: &str, kind: CapabilityKind, value: CapabilityValue) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_presence_to_protocol_independent_console_state() {
        let presence = Presence {
            service_id: "00000000-0000-0000-0200-00125a8a0960".into(),
            device_id: "10000000-0000-0000-0200-00125a8a0960".into(),
            firmware_version: "2.0.17559.0".into(),
            source_ip: "10.0.0.42".parse().expect("IP"),
            lease_seconds: 4,
        };
        let values = observations(&presence, None);

        assert_eq!(
            address(&presence.device_id),
            "xbox_360:10000000-0000-0000-0200-00125a8a0960"
        );
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::Running && value.value == CapabilityValue::Boolean(true)
        }));
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::SettingsRevision
                && value.value == CapabilityValue::Text("2.0.17559.0".into())
        }));
    }
}
