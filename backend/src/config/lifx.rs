use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr},
    path::Path,
};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct LifxConfig {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub broadcast_address: Ipv4Addr,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub transition_ms: u32,
    pub devices: Vec<LifxDeviceConfig>,
}

impl Default for LifxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_enabled: true,
            scan_seconds: 60,
            search_seconds: 3,
            broadcast_address: Ipv4Addr::BROADCAST,
            poll_seconds: 5,
            timeout_seconds: 3,
            transition_ms: 300,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct LifxDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub target: String,
    pub relay_count: Option<u8>,
}

impl Default for LifxDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: String::new(),
            port: 56_700,
            target: String::new(),
            relay_count: None,
        }
    }
}

pub(super) fn validate(config: &LifxConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (2..=3_600).contains(&config.poll_seconds)
            && (10..=86_400).contains(&config.scan_seconds)
            && (1..=10).contains(&config.search_seconds)
            && config.search_seconds < config.scan_seconds
            && !config.broadcast_address.is_unspecified()
            && (1..=30).contains(&config.timeout_seconds)
            && config.transition_ms <= 60_000,
        "{}: LIFX timing values are out of range",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut targets = HashSet::new();
    for device in &config.devices {
        let safe_id = !device.id.is_empty()
            && device.id.len() <= 80
            && device.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        anyhow::ensure!(
            safe_id
                && ids.insert(device.id.to_ascii_lowercase())
                && !device.name.trim().is_empty()
                && device.name.len() <= 100
                && device.host.parse::<IpAddr>().is_ok()
                && device.port > 0
                && parse_target(&device.target).is_some()
                && device
                    .relay_count
                    .is_none_or(|count| (1..=8).contains(&count))
                && targets.insert(device.target.to_ascii_lowercase()),
            "{}: LIFX devices require a unique safe id, name, literal IP and six-byte target MAC",
            path.display()
        );
    }
    Ok(())
}

pub(crate) fn parse_target(value: &str) -> Option<[u8; 8]> {
    let compact = value.replace([':', '-'], "");
    if compact.len() != 12 {
        return None;
    }
    let mut target = [0_u8; 8];
    for (index, chunk) in compact.as_bytes().chunks_exact(2).enumerate() {
        target[index] = u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;
    }
    Some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colon_and_dash_separated_targets() {
        assert_eq!(
            parse_target("d0:73:d5:12:34:56"),
            parse_target("d0-73-d5-12-34-56")
        );
        assert_eq!(
            parse_target("d0:73:d5:12:34:56").expect("target")[..6],
            [0xd0, 0x73, 0xd5, 0x12, 0x34, 0x56]
        );
    }
}
