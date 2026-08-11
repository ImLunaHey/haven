use super::ThreadBorderRouter;
use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent};
use std::{collections::HashMap, time::Duration};

const SERVICE_TYPE: &str = "_meshcop._udp.local.";

pub(super) async fn discover(search_seconds: u64) -> Result<Vec<ThreadBorderRouter>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("Thread discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<ThreadBorderRouter>> {
    let daemon = ServiceDaemon::new().context("could not start Thread mDNS discovery")?;
    let events = daemon
        .browse(SERVICE_TYPE)
        .context("could not browse the Thread MeshCoP service")?;
    let deadline = std::time::Instant::now() + window;
    let mut routers = HashMap::new();
    while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
        match events.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                if let Some(router) = descriptor(&info) {
                    routers.insert(router.id.clone(), router);
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.stop_browse(SERVICE_TYPE);
    let _ = daemon.shutdown();
    let mut routers = routers.into_values().collect::<Vec<_>>();
    routers.sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
    Ok(routers)
}

fn descriptor(info: &ResolvedService) -> Option<ThreadBorderRouter> {
    let mut addresses = info
        .get_addresses()
        .iter()
        .filter(|address| !address.to_ip_addr().is_unspecified())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if addresses.is_empty() {
        return None;
    }
    addresses.sort();
    let border_agent_id = hex_property(info, "id", 32);
    let extended_address = hex_property(info, "xa", 16);
    let id = border_agent_id
        .as_ref()
        .or(extended_address.as_ref())
        .map_or_else(
            || format!("thread:{}", info.get_fullname().to_ascii_lowercase()),
            |identity| format!("thread:{identity}"),
        );
    Some(ThreadBorderRouter {
        id,
        name: instance_name(info.get_fullname()),
        vendor: text_property(info, "vn"),
        model: text_property(info, "mn"),
        hostname: info.get_hostname().trim_end_matches('.').into(),
        addresses,
        port: info.get_port(),
        network_name: text_property(info, "nn"),
        extended_pan_id: hex_property(info, "xp", 16),
        thread_version: text_property(info, "tv"),
        protocol_version: text_property(info, "rv"),
        border_agent_id,
        extended_address,
        domain_name: text_property(info, "dn"),
        state_bitmap: integer_property(info, "sb"),
    })
}

fn text_property(info: &ResolvedService, key: &str) -> Option<String> {
    let bytes = info.get_property_val(key).flatten()?;
    if bytes.is_empty() || bytes.len() > 160 {
        return None;
    }
    std::str::from_utf8(bytes)
        .ok()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn hex_property(info: &ResolvedService, key: &str, max_bytes: usize) -> Option<String> {
    let bytes = info.get_property_val(key).flatten()?;
    (!bytes.is_empty() && bytes.len() <= max_bytes).then(|| hex::encode_upper(bytes))
}

fn integer_property(info: &ResolvedService, key: &str) -> Option<u32> {
    let bytes = info.get_property_val(key).flatten()?;
    match bytes.len() {
        1 => Some(u32::from(bytes[0])),
        2 => Some(u32::from(u16::from_be_bytes([bytes[0], bytes[1]]))),
        4 => Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        _ => text_property(info, key)?.parse().ok(),
    }
}

fn instance_name(fullname: &str) -> String {
    fullname
        .strip_suffix(SERVICE_TYPE)
        .unwrap_or(fullname)
        .trim_end_matches('.')
        .replace("\\.", ".")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdns_sd::{ServiceInfo, TxtProperty};

    fn resolved(properties: &[(&str, &[u8])]) -> ResolvedService {
        let properties = properties
            .iter()
            .map(|(key, value)| TxtProperty::from((*key, *value)))
            .collect::<Vec<_>>();
        ServiceInfo::new(
            SERVICE_TYPE,
            "Lounge room",
            "lounge-router.local.",
            "10.0.0.20,fd00::20",
            49153,
            properties,
        )
        .expect("valid service")
        .as_resolved_service()
    }

    #[test]
    fn maps_text_and_binary_meshcop_properties_without_loss() {
        let router = descriptor(&resolved(&[
            ("vn", b"Apple"),
            ("mn", b"BorderRouter"),
            ("nn", b"MyHome"),
            ("xp", &[0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80]),
            ("xa", &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11]),
            ("tv", b"1.3.0"),
            ("rv", b"1"),
            ("sb", &[0, 0, 0x0D, 0x80]),
        ]))
        .expect("Thread router");

        assert_eq!(router.vendor.as_deref(), Some("Apple"));
        assert_eq!(router.network_name.as_deref(), Some("MyHome"));
        assert_eq!(router.extended_pan_id.as_deref(), Some("1020304050607080"));
        assert_eq!(router.id, "thread:AABBCCDDEEFF0011");
        assert_eq!(router.state_bitmap, Some(0x0D80));
        assert_eq!(router.addresses.len(), 2);
    }

    #[test]
    fn rejects_services_without_a_routable_address() {
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            "Empty",
            "empty.local.",
            "0.0.0.0",
            49153,
            vec![TxtProperty::from(("rv", "1"))],
        )
        .expect("valid service")
        .as_resolved_service();

        assert!(descriptor(&info).is_none());
    }
}
