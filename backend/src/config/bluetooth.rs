use crate::domain::CapabilityKind;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothConfig {
    pub enabled: bool,
    pub adapter: String,
    pub active_scan: bool,
    pub keys: HashMap<String, String>,
    pub gatt_devices: Vec<BluetoothGattDeviceConfig>,
}

impl Default for BluetoothConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            adapter: "auto".into(),
            active_scan: false,
            keys: HashMap::new(),
            gatt_devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothGattDeviceConfig {
    pub address: String,
    pub name: String,
    pub poll_seconds: u64,
    pub characteristics: Vec<BluetoothGattCharacteristicConfig>,
}

impl Default for BluetoothGattDeviceConfig {
    fn default() -> Self {
        Self {
            address: String::new(),
            name: "Bluetooth device".into(),
            poll_seconds: 30,
            characteristics: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BluetoothGattCharacteristicConfig {
    pub uuid: String,
    pub kind: CapabilityKind,
    pub format: BluetoothGattValueFormat,
    pub scale: f64,
    pub offset: f64,
    pub unit: String,
    pub writable: bool,
}

impl Default for BluetoothGattCharacteristicConfig {
    fn default() -> Self {
        Self {
            uuid: String::new(),
            kind: CapabilityKind::Count,
            format: BluetoothGattValueFormat::Uint8,
            scale: 1.0,
            offset: 0.0,
            unit: String::new(),
            writable: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BluetoothGattValueFormat {
    Boolean,
    Uint8,
    Uint16Le,
    Int16Le,
    Uint32Le,
    Int32Le,
    Float32Le,
    Utf8,
}

pub(super) fn validate(config: &BluetoothConfig, path: &Path) -> Result<()> {
    for (address, key) in &config.keys {
        anyhow::ensure!(
            hex::decode(key).is_ok_and(|bytes| bytes.len() == 16),
            "{}: bluetooth key for {address} must contain exactly 32 hexadecimal characters",
            path.display()
        );
    }
    let mut gatt_addresses = HashSet::new();
    for device in &config.gatt_devices {
        anyhow::ensure!(
            !device.address.trim().is_empty()
                && !device.name.trim().is_empty()
                && (5..=3_600).contains(&device.poll_seconds),
            "{}: Bluetooth GATT devices require address, name, and a poll interval between 5 and 3600 seconds",
            path.display()
        );
        anyhow::ensure!(
            gatt_addresses.insert(device.address.to_ascii_lowercase()),
            "{}: Bluetooth GATT device addresses must be unique",
            path.display()
        );
        for characteristic in &device.characteristics {
            anyhow::ensure!(
                uuid::Uuid::parse_str(&characteristic.uuid).is_ok()
                    && characteristic.scale.is_finite()
                    && characteristic.offset.is_finite()
                    && characteristic.unit.len() <= 24,
                "{}: Bluetooth GATT characteristics require a UUID, finite codec values, and a short unit",
                path.display()
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn encryption_keys_are_hot_reloadable_config_values() {
        let config: Config = toml::from_str(
            "[bluetooth]\nenabled = true\n[bluetooth.keys]\n\"A5:80:8F:E6:48:54\" = \"231d39c1d7cc1ab1aee224cd096db932\"",
        )
        .expect("valid encrypted sensor config");
        assert_eq!(config.bluetooth.keys.len(), 1);
        assert!(config.validate(Path::new("test.toml")).is_ok());
        let mut invalid = config;
        invalid
            .bluetooth
            .keys
            .insert("sensor".into(), "not-a-key".into());
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn gatt_devices_require_unique_addresses_and_valid_characteristics() {
        let config: Config = toml::from_str(
            r#"[bluetooth]
enabled = true

[[bluetooth.gatt_devices]]
address = "AA:BB:CC:DD:EE:FF"
name = "Desk sensor"

[[bluetooth.gatt_devices.characteristics]]
uuid = "00002a6e-0000-1000-8000-00805f9b34fb"
kind = "temperature"
format = "int16_le"
scale = 0.01
unit = "°C""#,
        )
        .expect("valid GATT config");
        assert!(config.validate(Path::new("test.toml")).is_ok());

        let mut duplicate = config;
        duplicate
            .bluetooth
            .gatt_devices
            .push(duplicate.bluetooth.gatt_devices[0].clone());
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }
}
