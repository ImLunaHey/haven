use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use std::{collections::HashMap, net::IpAddr, time::Duration};

const SERVICE_TYPE: &str = "_hue._tcp.local.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredBridge {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: Option<String>,
}

pub async fn discover(search_seconds: u64) -> Result<Vec<DiscoveredBridge>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("Hue discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<DiscoveredBridge>> {
    let daemon = ServiceDaemon::new().context("could not start Hue mDNS discovery")?;
    let events = daemon
        .browse(SERVICE_TYPE)
        .context("could not browse Hue mDNS service")?;
    let deadline = std::time::Instant::now() + window;
    let mut bridges = HashMap::new();
    while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
        match events.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                if let Some(bridge) = descriptor(&info) {
                    bridges.insert(bridge.id.clone(), bridge);
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.stop_browse(SERVICE_TYPE);
    let _ = daemon.shutdown();
    let mut bridges = bridges.into_values().collect::<Vec<_>>();
    bridges.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(bridges)
}

fn descriptor(info: &ResolvedService) -> Option<DiscoveredBridge> {
    let host = preferred_address(info.get_addresses())?;
    let compact = normalize_bridge_id(&property(info, &["bridgeid", "id"])?)?;
    let suffix = compact
        .get(compact.len().saturating_sub(6)..)?
        .to_ascii_uppercase();
    Some(DiscoveredBridge {
        id: format!("hue-{compact}"),
        name: property(info, &["name"]).unwrap_or_else(|| format!("Hue Bridge {suffix}")),
        base_url: format!("https://{host}"),
        model: property(info, &["modelid", "model"]),
    })
}

fn normalize_bridge_id(raw: &str) -> Option<String> {
    let compact = raw
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase();
    (12..=32).contains(&compact.len()).then_some(compact)
}

fn property(info: &ResolvedService, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        info.get_property_val_str(key)
            .map(str::trim)
            .filter(|value| !value.is_empty() && value.len() <= 160)
            .map(str::to_owned)
    })
}

fn preferred_address(addresses: &std::collections::HashSet<ScopedIp>) -> Option<IpAddr> {
    addresses
        .iter()
        .find(|address| address.is_ipv4())
        .map(ScopedIp::to_ip_addr)
        .or_else(|| {
            addresses
                .iter()
                .map(ScopedIp::to_ip_addr)
                .find(|address| !address.is_unspecified())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_ids_accept_only_bounded_hex_identity() {
        assert_eq!(
            normalize_bridge_id("00:17:88:FF:FE:12:34:56").as_deref(),
            Some("001788fffe123456")
        );
        assert!(normalize_bridge_id("not-a-bridge").is_none());
    }
}
