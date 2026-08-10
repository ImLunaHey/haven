use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ZWaveConfig {
    pub enabled: bool,
    pub serial_port: String,
    pub node_command: String,
    pub driver_script: String,
    pub cache_dir: String,
    pub network_backup: String,
    pub s2_access_control_key: String,
    pub s2_authenticated_key: String,
    pub s2_unauthenticated_key: String,
    pub s0_legacy_key: String,
    pub s2_lr_access_control_key: String,
    pub s2_lr_authenticated_key: String,
}

impl Default for ZWaveConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            serial_port: "/dev/ttyACM0".into(),
            node_command: "node".into(),
            driver_script: "../zwave-driver/driver.mjs".into(),
            cache_dir: "data/zwave/cache".into(),
            network_backup: "data/zwave/controller.nvm".into(),
            s2_access_control_key: String::new(),
            s2_authenticated_key: String::new(),
            s2_unauthenticated_key: String::new(),
            s0_legacy_key: String::new(),
            s2_lr_access_control_key: String::new(),
            s2_lr_authenticated_key: String::new(),
        }
    }
}

pub(super) fn validate(config: &ZWaveConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !config.serial_port.trim().is_empty()
            && !config.node_command.trim().is_empty()
            && !config.driver_script.trim().is_empty()
            && !config.cache_dir.trim().is_empty()
            && !config.network_backup.trim().is_empty(),
        "{}: Z-Wave requires a serial port, driver command, driver script, cache directory, and backup path",
        path.display()
    );
    if config.enabled {
        validate_security_keys(config, path)?;
    }
    Ok(())
}

fn validate_security_keys(config: &ZWaveConfig, path: &Path) -> Result<()> {
    let mut keys = HashSet::new();
    for (label, key) in [
        ("S2 Access Control", &config.s2_access_control_key),
        ("S2 Authenticated", &config.s2_authenticated_key),
        ("S2 Unauthenticated", &config.s2_unauthenticated_key),
        ("S0 Legacy", &config.s0_legacy_key),
        (
            "Long Range S2 Access Control",
            &config.s2_lr_access_control_key,
        ),
        (
            "Long Range S2 Authenticated",
            &config.s2_lr_authenticated_key,
        ),
    ] {
        anyhow::ensure!(
            hex::decode(key).is_ok_and(|bytes| bytes.len() == 16),
            "{}: Z-Wave {label} key must contain exactly 32 hexadecimal characters",
            path.display()
        );
        anyhow::ensure!(
            keys.insert(key.to_ascii_lowercase()),
            "{}: every Z-Wave security class must use a distinct key",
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
    fn enabled_controller_requires_every_security_key() {
        let mut config = Config::default();
        config.zwave.enabled = true;
        assert!(config.validate(Path::new("test.toml")).is_err());
        config.zwave.s2_access_control_key = "00112233445566778899aabbccddeeff".into();
        config.zwave.s2_authenticated_key = "10112233445566778899aabbccddeeff".into();
        config.zwave.s2_unauthenticated_key = "20112233445566778899aabbccddeeff".into();
        config.zwave.s0_legacy_key = "30112233445566778899aabbccddeeff".into();
        config.zwave.s2_lr_access_control_key = "40112233445566778899aabbccddeeff".into();
        config.zwave.s2_lr_authenticated_key = "50112233445566778899aabbccddeeff".into();
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn security_keys_must_be_distinct() {
        let mut config = Config::default();
        config.zwave.enabled = true;
        let key = "00112233445566778899aabbccddeeff".to_owned();
        config.zwave.s2_access_control_key.clone_from(&key);
        config.zwave.s2_authenticated_key.clone_from(&key);
        config.zwave.s2_unauthenticated_key.clone_from(&key);
        config.zwave.s0_legacy_key.clone_from(&key);
        config.zwave.s2_lr_access_control_key.clone_from(&key);
        config.zwave.s2_lr_authenticated_key = key;

        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
