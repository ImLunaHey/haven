use super::ShellyCandidate;
use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use std::{collections::HashMap, net::IpAddr, time::Duration};

const SERVICE_TYPES: [&str; 2] = ["_shelly._tcp.local.", "_http._tcp.local."];

pub async fn discover(search_seconds: u64) -> Result<Vec<ShellyCandidate>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("Shelly discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<ShellyCandidate>> {
    let daemon = ServiceDaemon::new().context("could not start Shelly mDNS discovery")?;
    let mut receivers = Vec::new();
    for service_type in SERVICE_TYPES {
        receivers.push((
            service_type,
            daemon
                .browse(service_type)
                .context("could not browse Shelly mDNS service")?,
        ));
    }
    let deadline = std::time::Instant::now() + window;
    let mut devices = HashMap::new();
    while std::time::Instant::now() < deadline {
        for (service_type, events) in &receivers {
            if let Ok(ServiceEvent::ServiceResolved(info)) =
                events.recv_timeout(Duration::from_millis(100))
                && let Some(device) = descriptor(&info, service_type)
            {
                devices.entry(device.id.clone()).or_insert(device);
            }
        }
    }
    for (service_type, _) in receivers {
        let _ = daemon.stop_browse(service_type);
    }
    let _ = daemon.shutdown();
    let mut devices = devices.into_values().collect::<Vec<_>>();
    devices.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(devices)
}

fn descriptor(info: &ResolvedService, service_type: &str) -> Option<ShellyCandidate> {
    let instance = service_instance(info.get_fullname());
    if service_type == "_http._tcp.local." && !instance.to_ascii_lowercase().starts_with("shelly") {
        return None;
    }
    let host = preferred_address(info.get_addresses())?;
    let raw_id = property(info, &["id", "mac"]).unwrap_or_else(|| instance.clone());
    let id = normalize_id(&raw_id)?;
    let name = property(info, &["name"]).unwrap_or_else(|| consumer_name(&instance));
    let port = info.get_port();
    let base_url = if port == 80 {
        format!("http://{host}")
    } else {
        format!("http://{host}:{port}")
    };
    Some(ShellyCandidate {
        id,
        name,
        base_url,
        model: property(info, &["model", "app", "type"]),
        generation: property(info, &["gen"]).and_then(|value| value.parse().ok()),
    })
}

fn service_instance(fullname: &str) -> String {
    fullname
        .split("._")
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Shelly")
        .to_owned()
}

fn consumer_name(instance: &str) -> String {
    instance
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_id(value: &str) -> Option<String> {
    let normalized = value
        .chars()
        .filter_map(|character| {
            character
                .is_ascii_alphanumeric()
                .then(|| character.to_ascii_lowercase())
                .or_else(|| matches!(character, '-' | '_').then_some('-'))
        })
        .take(80)
        .collect::<String>();
    (!normalized.is_empty()).then_some(normalized)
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
    fn discovery_identity_is_stable_and_bounded() {
        assert_eq!(
            normalize_id("ShellyPlus1-AABBCCDDEEFF").as_deref(),
            Some("shellyplus1-aabbccddeeff")
        );
        assert_eq!(consumer_name("Shelly1PM-AABBCC"), "Shelly1PM AABBCC");
        assert!(normalize_id("***").is_none());
    }
}
