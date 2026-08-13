use crate::{Device, Error, PairingRequirement, Protocol, Result, Service};
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    time::Duration,
};

const COMPANION: &str = "_companion-link._tcp.local.";
const AIRPLAY: &str = "_airplay._tcp.local.";
const RAOP: &str = "_raop._tcp.local.";

pub async fn discover(window: Duration) -> Result<Vec<Device>> {
    tokio::task::spawn_blocking(move || discover_blocking(window))
        .await
        .map_err(|error| Error::Discovery(format!("discovery task failed: {error}")))?
}

fn discover_blocking(window: Duration) -> Result<Vec<Device>> {
    let daemon = ServiceDaemon::new()
        .map_err(|error| Error::Discovery(format!("could not start mDNS: {error}")))?;
    let browsers = [COMPANION, AIRPLAY, RAOP]
        .into_iter()
        .map(|kind| {
            daemon
                .browse(kind)
                .map(|receiver| (kind, receiver))
                .map_err(|error| Error::Discovery(format!("could not browse {kind}: {error}")))
        })
        .collect::<Result<Vec<_>>>()?;
    let deadline = std::time::Instant::now() + window;
    let mut drafts = HashMap::<IpAddr, Draft>::new();
    while std::time::Instant::now() < deadline {
        let mut received = false;
        for (kind, events) in &browsers {
            while let Ok(event) = events.try_recv() {
                received = true;
                if let ServiceEvent::ServiceResolved(info) = event {
                    merge(&mut drafts, kind, &info);
                }
            }
        }
        if !received {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    for (kind, _) in &browsers {
        let _ = daemon.stop_browse(kind);
    }
    let _ = daemon.shutdown();
    let mut merged = HashMap::<String, Device>::new();
    for device in drafts.into_values().filter_map(Draft::finish) {
        let key = normalize_identifier(&device.identifier);
        if let Some(current) = merged.get_mut(&key) {
            merge_device(current, device);
        } else {
            merged.insert(key, device);
        }
    }
    let mut devices = merged.into_values().collect::<Vec<_>>();
    devices.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then(left.identifier.cmp(&right.identifier))
    });
    Ok(devices)
}

fn merge_device(current: &mut Device, candidate: Device) {
    if !current.address.is_ipv4() && candidate.address.is_ipv4() {
        current.address = candidate.address;
    }
    current.identifiers.extend(candidate.identifiers);
    current.identifiers.sort();
    current
        .identifiers
        .dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    for service in candidate.services {
        if let Some(existing) = current
            .services
            .iter_mut()
            .find(|existing| existing.protocol == service.protocol)
        {
            if existing.identifier.is_none() {
                existing.identifier = service.identifier;
            }
        } else {
            current.services.push(service);
        }
    }
    current
        .services
        .sort_by_key(|service| match service.protocol {
            Protocol::Companion => 0,
            Protocol::AirPlay => 1,
            Protocol::Raop => 2,
        });
}

fn normalize_identifier(value: &str) -> String {
    value
        .chars()
        .filter(|value| value.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[derive(Default)]
struct Draft {
    address: Option<IpAddr>,
    names: Vec<String>,
    identifiers: HashSet<String>,
    model_id: Option<String>,
    version: Option<String>,
    mac: Option<String>,
    services: Vec<Service>,
}

impl Draft {
    fn finish(mut self) -> Option<Device> {
        let address = self.address?;
        if !self.model_id.as_deref().is_some_and(|model| {
            model.starts_with("AppleTV") || model.starts_with("AudioAccessory")
        }) {
            return None;
        }
        self.services.sort_by_key(|service| match service.protocol {
            Protocol::Companion => 0,
            Protocol::AirPlay => 1,
            Protocol::Raop => 2,
        });
        let identifier = self
            .services
            .iter()
            .find(|service| service.protocol == Protocol::AirPlay)
            .and_then(|service| service.identifier.clone())
            .or_else(|| {
                self.services
                    .iter()
                    .find(|service| service.protocol == Protocol::Companion)
                    .and_then(|service| service.identifier.clone())
            })
            .or_else(|| self.mac.clone())
            .or_else(|| self.identifiers.iter().next().cloned())?;
        self.identifiers.insert(identifier.clone());
        let mut identifiers = self.identifiers.into_iter().collect::<Vec<_>>();
        identifiers.sort();
        let model_id = self.model_id;
        let operating_system = match model_id.as_deref() {
            Some(model) if model.starts_with("AppleTV") => "tvos",
            Some(model) if model.starts_with("AudioAccessory") => "audioos",
            _ => "unknown",
        }
        .to_owned();
        let model = model_id
            .as_deref()
            .map(model_name)
            .unwrap_or("Apple media device")
            .to_owned();
        let name = self
            .names
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or_else(|| "Apple media device".into());
        Some(Device {
            identifier,
            identifiers,
            name,
            address,
            model,
            model_id,
            operating_system,
            version: self.version,
            mac: self.mac,
            services: self.services,
        })
    }
}

fn merge(drafts: &mut HashMap<IpAddr, Draft>, kind: &str, info: &ResolvedService) {
    let Some(address) = preferred_address(info.get_addresses()) else {
        return;
    };
    let draft = drafts.entry(address).or_default();
    draft.address = Some(address);
    let instance = instance_name(info.get_fullname(), kind);
    let (protocol, name, identifier, model, version, mac, pairing) = match kind {
        COMPANION => {
            let flags = hex_property(info, "rpfl").unwrap_or_default();
            let pairing = if flags & 0x04 != 0 {
                PairingRequirement::Disabled
            } else if flags & 0x4000 != 0 {
                PairingRequirement::Mandatory
            } else {
                PairingRequirement::Unsupported
            };
            (
                Protocol::Companion,
                instance,
                property(info, "rpmrtid"),
                property(info, "rpmd"),
                None,
                property(info, "rpba"),
                pairing,
            )
        }
        AIRPLAY => {
            let pairing = media_pairing(info);
            let mac = property(info, "deviceid");
            (
                Protocol::AirPlay,
                instance,
                mac.clone(),
                property(info, "model"),
                property(info, "osvers"),
                mac,
                pairing,
            )
        }
        RAOP => {
            let name = instance
                .split_once('@')
                .map_or_else(|| instance.clone(), |(_, name)| name.to_owned());
            let identifier = instance
                .split_once('@')
                .map(|(id, _)| id.to_owned())
                .or_else(|| property(info, "pk"));
            (
                Protocol::Raop,
                name,
                identifier,
                property(info, "am"),
                property(info, "ov"),
                None,
                media_pairing(info),
            )
        }
        _ => return,
    };
    draft.names.push(name);
    if let Some(identifier) = &identifier {
        draft.identifiers.insert(identifier.clone());
    }
    if draft.model_id.is_none() {
        draft.model_id = model;
    }
    if draft.version.is_none() {
        draft.version = version;
    }
    if draft.mac.is_none() {
        draft.mac = mac;
    }
    draft
        .services
        .retain(|service| service.protocol != protocol);
    draft.services.push(Service {
        protocol,
        identifier,
        port: info.get_port(),
        pairing,
        paired: false,
    });
}

fn media_pairing(info: &ResolvedService) -> PairingRequirement {
    if property(info, "acl").as_deref() == Some("1") {
        return PairingRequirement::Disabled;
    }
    if property(info, "act").as_deref() == Some("2") {
        return PairingRequirement::Unsupported;
    }
    let flags = property(info, "sf")
        .or_else(|| property(info, "flags"))
        .and_then(|value| parse_hex(&value))
        .unwrap_or_default();
    if flags & (0x200 | 0x8) != 0 {
        PairingRequirement::Mandatory
    } else {
        PairingRequirement::NotNeeded
    }
}

fn hex_property(info: &ResolvedService, key: &str) -> Option<u64> {
    property(info, key).and_then(|value| parse_hex(&value))
}

fn parse_hex(value: &str) -> Option<u64> {
    u64::from_str_radix(value.trim().trim_start_matches("0x"), 16).ok()
}

fn property(info: &ResolvedService, key: &str) -> Option<String> {
    info.get_property_val_str(key)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 200)
        .map(str::to_owned)
}

fn preferred_address(addresses: &HashSet<ScopedIp>) -> Option<IpAddr> {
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

fn instance_name(fullname: &str, kind: &str) -> String {
    fullname
        .strip_suffix(kind)
        .unwrap_or(fullname)
        .trim_end_matches('.')
        .replace("\\.", ".")
}

fn model_name(model: &str) -> &str {
    match model {
        "AppleTV14,1" => "Apple TV 4K (3rd generation)",
        "AppleTV11,1" => "Apple TV 4K (2nd generation)",
        "AppleTV6,2" => "Apple TV 4K",
        "AppleTV5,3" => "Apple TV HD",
        "AudioAccessory6,1" => "HomePod (2nd generation)",
        value if value.starts_with("AudioAccessory5,") => "HomePod mini",
        value if value.starts_with("AudioAccessory") => "HomePod",
        value if value.starts_with("AppleTV") => "Apple TV",
        value => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pairing_flags_and_known_models() {
        assert_eq!(parse_hex("0x367A2"), Some(0x367A2));
        assert_eq!(model_name("AppleTV14,1"), "Apple TV 4K (3rd generation)");
        assert_eq!(model_name("AudioAccessory5,1"), "HomePod mini");
    }
}
