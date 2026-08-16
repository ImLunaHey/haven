use std::{collections::HashMap, net::IpAddr, time::Duration};

use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};

const SERVICE_TYPE: &str = "_http._tcp.local.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredController {
    pub id: String,
    pub name: String,
    pub host: String,
}

pub async fn discover(search_seconds: u64) -> Result<Vec<DiscoveredController>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("Bosch discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<DiscoveredController>> {
    let daemon = ServiceDaemon::new().context("could not start Bosch mDNS discovery")?;
    let events = daemon
        .browse(SERVICE_TYPE)
        .context("could not browse HTTP mDNS services")?;
    let deadline = std::time::Instant::now() + window;
    let mut controllers = HashMap::new();
    while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
        match events.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                if let Some(controller) = descriptor(&info) {
                    controllers.insert(controller.host.clone(), controller);
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.stop_browse(SERVICE_TYPE);
    let _ = daemon.shutdown();
    let mut controllers = controllers.into_values().collect::<Vec<_>>();
    controllers.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(controllers)
}

fn descriptor(info: &ResolvedService) -> Option<DiscoveredController> {
    let instance = info.get_fullname().split('.').next()?.trim();
    if !instance.to_ascii_lowercase().starts_with("bosch shc") {
        return None;
    }
    let address = preferred_address(info.get_addresses())?;
    if !crate::config::is_local(address) {
        return None;
    }
    let compact = instance
        .bytes()
        .filter(|byte| byte.is_ascii_alphanumeric())
        .take(48)
        .map(char::from)
        .collect::<String>()
        .to_ascii_lowercase();
    Some(DiscoveredController {
        id: format!("bosch-{compact}"),
        name: instance.to_owned(),
        host: address.to_string(),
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
