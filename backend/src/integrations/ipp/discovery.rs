use super::IppPrinter;
use anyhow::{Context, Result};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use std::{collections::HashMap, net::IpAddr, time::Duration};

const SERVICE_TYPES: [(&str, bool); 2] = [("_ipp._tcp.local.", false), ("_ipps._tcp.local.", true)];

pub async fn discover(search_seconds: u64) -> Result<Vec<IppPrinter>> {
    tokio::task::spawn_blocking(move || discover_blocking(Duration::from_secs(search_seconds)))
        .await
        .context("IPP discovery task failed")?
}

fn discover_blocking(window: Duration) -> Result<Vec<IppPrinter>> {
    let daemon = ServiceDaemon::new().context("could not start printer mDNS discovery")?;
    let mut receivers = Vec::new();
    for (service_type, secure) in SERVICE_TYPES {
        receivers.push((
            service_type,
            secure,
            daemon
                .browse(service_type)
                .context("could not browse IPP mDNS service")?,
        ));
    }
    let deadline = std::time::Instant::now() + window;
    let mut printers = HashMap::new();
    while std::time::Instant::now() < deadline {
        for (_, secure, events) in &receivers {
            if let Ok(ServiceEvent::ServiceResolved(info)) =
                events.recv_timeout(Duration::from_millis(100))
                && let Some(printer) = descriptor(&info, *secure)
            {
                let replace = printers
                    .get(&printer.id)
                    .is_none_or(|current: &IppPrinter| printer.secure && !current.secure);
                if replace {
                    printers.insert(printer.id.clone(), printer);
                }
            }
        }
    }
    for (service_type, _, _) in receivers {
        let _ = daemon.stop_browse(service_type);
    }
    let _ = daemon.shutdown();
    let mut printers = printers.into_values().collect::<Vec<_>>();
    printers.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(printers)
}

fn descriptor(info: &ResolvedService, secure: bool) -> Option<IppPrinter> {
    let host = preferred_address(info.get_addresses())?;
    let id = property(info, &["UUID", "uuid"])
        .unwrap_or_else(|| info.get_fullname().trim_end_matches('.').to_owned());
    let name = property(info, &["ty", "product", "note"])
        .unwrap_or_else(|| service_instance(info.get_fullname()));
    let manufacturer = property(info, &["usb_MFG", "mfg"]);
    let model = property(info, &["usb_MDL", "product", "ty"]);
    let resource = property(info, &["rp"])
        .unwrap_or_else(|| "ipp/print".into())
        .trim_start_matches('/')
        .to_owned();
    Some(IppPrinter {
        id,
        name,
        manufacturer,
        model,
        host,
        port: info.get_port(),
        resource,
        secure,
    })
}

fn property(info: &ResolvedService, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        info.get_property_val_str(key)
            .map(str::trim)
            .filter(|value| !value.is_empty() && value.len() <= 160)
            .map(str::to_owned)
    })
}

fn service_instance(fullname: &str) -> String {
    fullname
        .split("._ipp")
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("Network printer")
        .to_owned()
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
    fn service_names_have_a_consumer_friendly_fallback() {
        assert_eq!(
            service_instance("Office Printer._ipp._tcp.local."),
            "Office Printer"
        );
        assert_eq!(service_instance(""), "Network printer");
    }
}
