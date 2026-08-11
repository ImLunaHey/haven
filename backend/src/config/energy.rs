use std::{collections::HashSet, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct EnergyConfig {
    pub estimate_unmetered: bool,
    pub light_active_w: f64,
    pub light_standby_w: f64,
    pub fan_active_w: f64,
    pub fan_standby_w: f64,
    pub media_active_w: f64,
    pub media_standby_w: f64,
    pub device_estimates: Vec<DeviceEnergyEstimateConfig>,
}

impl Default for EnergyConfig {
    fn default() -> Self {
        Self {
            estimate_unmetered: true,
            light_active_w: 9.0,
            light_standby_w: 0.4,
            fan_active_w: 35.0,
            fan_standby_w: 0.5,
            media_active_w: 15.0,
            media_standby_w: 2.0,
            device_estimates: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeviceEnergyEstimateConfig {
    pub device: String,
    pub active_power_w: f64,
    pub standby_power_w: f64,
    pub always_on: bool,
}

pub(super) fn validate(config: &EnergyConfig, path: &Path) -> Result<()> {
    for (name, value) in [
        ("light_active_w", config.light_active_w),
        ("light_standby_w", config.light_standby_w),
        ("fan_active_w", config.fan_active_w),
        ("fan_standby_w", config.fan_standby_w),
        ("media_active_w", config.media_active_w),
        ("media_standby_w", config.media_standby_w),
    ] {
        valid_power(value, name, path)?;
    }

    let mut devices = HashSet::new();
    for estimate in &config.device_estimates {
        let device = estimate.device.trim().to_lowercase();
        anyhow::ensure!(
            !device.is_empty(),
            "{}: energy.device_estimates.device cannot be empty",
            path.display()
        );
        anyhow::ensure!(
            devices.insert(device),
            "{}: energy.device_estimates contains duplicate device {}",
            path.display(),
            estimate.device
        );
        valid_power(
            estimate.active_power_w,
            "device_estimates.active_power_w",
            path,
        )?;
        valid_power(
            estimate.standby_power_w,
            "device_estimates.standby_power_w",
            path,
        )?;
        anyhow::ensure!(
            estimate.active_power_w > 0.0,
            "{}: energy.device_estimates.active_power_w must be greater than zero",
            path.display()
        );
        anyhow::ensure!(
            estimate.standby_power_w <= estimate.active_power_w,
            "{}: energy device standby power cannot exceed active power",
            path.display()
        );
    }
    Ok(())
}

fn valid_power(value: f64, name: &str, path: &Path) -> Result<()> {
    anyhow::ensure!(
        value.is_finite() && (0.0..=100_000.0).contains(&value),
        "{}: energy.{name} must be between 0 and 100000 W",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_enable_conservative_unmetered_estimates() {
        let config = EnergyConfig::default();
        assert!(config.estimate_unmetered);
        assert_eq!(config.light_active_w, 9.0);
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_duplicate_or_impossible_device_overrides() {
        let duplicate = DeviceEnergyEstimateConfig {
            device: "Floor Lamp".into(),
            active_power_w: 8.0,
            standby_power_w: 0.3,
            always_on: false,
        };
        let config = EnergyConfig {
            device_estimates: vec![
                duplicate.clone(),
                DeviceEnergyEstimateConfig {
                    device: "floor lamp".into(),
                    ..duplicate
                },
            ],
            ..EnergyConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());

        let config = EnergyConfig {
            device_estimates: vec![DeviceEnergyEstimateConfig {
                device: "Television".into(),
                active_power_w: 5.0,
                standby_power_w: 8.0,
                always_on: false,
            }],
            ..EnergyConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
