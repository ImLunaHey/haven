use crate::integrations::wake_on_lan::{normalise_mac, parse_mac};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, net::Ipv4Addr, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WakeOnLanConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub targets: Vec<WakeOnLanTargetConfig>,
}

impl Default for WakeOnLanConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 2,
            targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WakeOnLanTargetConfig {
    pub mac: String,
    pub name: String,
    pub host: String,
    pub broadcast: String,
    pub port: u16,
    pub secure_on: String,
}

impl Default for WakeOnLanTargetConfig {
    fn default() -> Self {
        Self {
            mac: String::new(),
            name: String::new(),
            host: String::new(),
            broadcast: "255.255.255.255".into(),
            port: 9,
            secure_on: String::new(),
        }
    }
}

pub(super) fn validate(config: &WakeOnLanConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds) && (1..=30).contains(&config.timeout_seconds),
        "{}: wake_on_lan poll_seconds must be 5..3600 and timeout_seconds must be 1..30",
        path.display()
    );
    let mut macs = HashSet::new();
    for target in &config.targets {
        anyhow::ensure!(
            !target.name.trim().is_empty()
                && target.name.len() <= 100
                && parse_mac(&target.mac).is_some()
                && target.broadcast.parse::<Ipv4Addr>().is_ok()
                && target.port > 0
                && (target.secure_on.is_empty() || parse_mac(&target.secure_on).is_some())
                && (target.host.is_empty()
                    || (target.host.len() <= 253 && !target.host.chars().any(char::is_whitespace))),
            "{}: Wake-on-LAN targets require a name, valid MAC/broadcast/port, optional six-byte SecureOn value, and optional host",
            path.display()
        );
        anyhow::ensure!(
            macs.insert(normalise_mac(&target.mac)),
            "{}: Wake-on-LAN target MAC addresses must be unique",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_valid_target() {
        let valid: Config = toml::from_str(
            r#"[wake_on_lan]
enabled = true

[[wake_on_lan.targets]]
mac = "00:11:22:AA:BB:CC"
name = "Storage server"
host = "10.0.0.20""#,
        )
        .expect("valid Wake-on-LAN config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_invalid_and_duplicate_mac_addresses() {
        let invalid: Config = toml::from_str(
            r#"[[wake_on_lan.targets]]
mac = "invalid"
name = "Storage server""#,
        )
        .expect("valid TOML shape");
        assert!(invalid.validate(Path::new("test.toml")).is_err());

        let duplicate: Config = toml::from_str(
            r#"[[wake_on_lan.targets]]
mac = "00:11:22:AA:BB:CC"
name = "Storage server"

[[wake_on_lan.targets]]
mac = "00-11-22-aa-bb-cc"
name = "Duplicate""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }
}
