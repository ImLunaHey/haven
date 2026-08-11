use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MatterConfig {
    pub enabled: bool,
    pub discovery_seconds: u64,
    pub fabric_storage: String,
    pub paa_roots: String,
    pub cd_roots: String,
    pub allow_test_roots: bool,
    pub admin_vendor_id: u16,
    pub fabric_id: u64,
    pub commissioner_node_id: u64,
    pub thread_dataset_hex: String,
    pub wifi_ssid: String,
    pub wifi_password: String,
}

impl Default for MatterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_seconds: 5,
            fabric_storage: "data/matter/controller-state.bin".into(),
            paa_roots: String::new(),
            cd_roots: String::new(),
            allow_test_roots: false,
            admin_vendor_id: 0xFFF1,
            fabric_id: 1,
            commissioner_node_id: 1,
            thread_dataset_hex: String::new(),
            wifi_ssid: String::new(),
            wifi_password: String::new(),
        }
    }
}

pub(super) fn validate(config: &MatterConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (1..=30).contains(&config.discovery_seconds),
        "{}: matter.discovery_seconds must be between 1 and 30",
        path.display()
    );
    anyhow::ensure!(
        !config.fabric_storage.trim().is_empty(),
        "{}: matter.fabric_storage cannot be empty",
        path.display()
    );
    anyhow::ensure!(
        config.fabric_id != 0 && config.commissioner_node_id != 0,
        "{}: Matter fabric and commissioner node IDs must be non-zero",
        path.display()
    );
    if config.enabled {
        anyhow::ensure!(
            config.allow_test_roots
                || (!config.paa_roots.trim().is_empty() && !config.cd_roots.trim().is_empty()),
            "{}: enabled Matter requires paa_roots and cd_roots; allow_test_roots is only for development devices",
            path.display()
        );
    }
    if !config.thread_dataset_hex.trim().is_empty() {
        anyhow::ensure!(
            hex::decode(config.thread_dataset_hex.trim()).is_ok(),
            "{}: matter.thread_dataset_hex must be hexadecimal",
            path.display()
        );
    }
    anyhow::ensure!(
        config.wifi_ssid.len() <= 32 && config.wifi_password.len() <= 64,
        "{}: Matter Wi-Fi SSID/password exceed protocol limits",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn requires_explicit_attestation_trust() {
        let production: Config = toml::from_str(
            "[matter]\nenabled = true\npaa_roots = 'certs/paa'\ncd_roots = 'certs/cd'",
        )
        .expect("valid Matter config");
        assert!(production.validate(Path::new("test.toml")).is_ok());

        let unsafe_default: Config =
            toml::from_str("[matter]\nenabled = true").expect("valid TOML shape");
        assert!(unsafe_default.validate(Path::new("test.toml")).is_err());

        let development: Config = toml::from_str(
            "[matter]\nenabled = true\nallow_test_roots = true\nthread_dataset_hex = '0a0b'",
        )
        .expect("valid development config");
        assert!(development.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn discovery_window_is_bounded() {
        let too_short = MatterConfig {
            discovery_seconds: 0,
            ..MatterConfig::default()
        };
        let too_long = MatterConfig {
            discovery_seconds: 31,
            ..MatterConfig::default()
        };
        assert!(validate(&too_short, Path::new("test.toml")).is_err());
        assert!(validate(&too_long, Path::new("test.toml")).is_err());
        assert!(validate(&MatterConfig::default(), Path::new("test.toml")).is_ok());
    }
}
