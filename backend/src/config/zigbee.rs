use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ZigbeeConfig {
    pub enabled: bool,
    pub transport: String,
    pub baud_rate: u32,
    pub channel: u8,
    pub network_backup: String,
    pub ota_storage: String,
}

impl Default for ZigbeeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            transport: "serial:///dev/ttyUSB0".into(),
            baud_rate: 115_200,
            channel: 15,
            network_backup: "data/zigbee-network.json".into(),
            ota_storage: "data/zigbee-ota".into(),
        }
    }
}

pub(super) fn validate(config: &ZigbeeConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (11..=26).contains(&config.channel),
        "{}: zigbee.channel must be between 11 and 26",
        path.display()
    );
    anyhow::ensure!(
        !config.network_backup.trim().is_empty(),
        "{}: zigbee.network_backup cannot be empty",
        path.display()
    );
    anyhow::ensure!(
        !config.ota_storage.trim().is_empty(),
        "{}: zigbee.ota_storage cannot be empty",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_and_persistence_paths_are_validated() {
        let mut config = ZigbeeConfig::default();
        assert!(validate(&config, Path::new("test.toml")).is_ok());

        config.channel = 27;
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.channel = 15;
        config.network_backup.clear();
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
