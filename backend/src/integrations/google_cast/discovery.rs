use super::GoogleCastDevice;
use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use std::{collections::HashMap, net::IpAddr, time::Duration};

const SERVICE_TYPE: &str = "_googlecast._tcp.local.";

pub async fn discover(search_seconds: u64) -> Result<Vec<GoogleCastDevice>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("Google Cast discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<GoogleCastDevice>> {
    let daemon = ServiceDaemon::new().context("could not start mDNS discovery")?;
    let events = daemon
        .browse(SERVICE_TYPE)
        .context("could not browse Google Cast mDNS service")?;
    let deadline = std::time::Instant::now() + window;
    let mut devices = HashMap::new();
    while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
        match events.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                if let Some(device) = descriptor(&info) {
                    devices.insert(device.id.clone(), device);
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.stop_browse(SERVICE_TYPE);
    let _ = daemon.shutdown();
    let mut devices = devices.into_values().collect::<Vec<_>>();
    devices.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(devices)
}

fn descriptor(info: &ResolvedService) -> Option<GoogleCastDevice> {
    let host = preferred_address(info.get_addresses())?;
    let id = bounded_property(info, "id")?;
    let name = bounded_property(info, "fn").unwrap_or_else(|| "Google Cast device".into());
    Some(GoogleCastDevice {
        id,
        name,
        model: bounded_property(info, "md"),
        host,
        port: info.get_port(),
    })
}

fn bounded_property(info: &ResolvedService, key: &str) -> Option<String> {
    info.get_property_val_str(key)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 160)
        .map(str::to_owned)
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
    fn prefers_ipv4_for_local_cast_connections() {
        let addresses = HashMap::from([
            (
                ScopedIp::from(IpAddr::from([0xfe80, 0, 0, 0, 0, 0, 0, 1])),
                (),
            ),
            (ScopedIp::from(IpAddr::from([10, 0, 0, 42])), ()),
        ])
        .into_keys()
        .collect();
        assert_eq!(
            preferred_address(&addresses),
            Some(IpAddr::from([10, 0, 0, 42]))
        );
    }
}
