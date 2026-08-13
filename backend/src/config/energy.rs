use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::EnergyMeterPlacement;

mod tariff;

pub use tariff::{EnergyTariffProviderConfig, EnergyTariffProviderKind};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct EnergyConfig {
    pub estimate_unmetered: bool,
    pub forecast_timezone: String,
    pub forecast_history_days: u32,
    pub sample_interval_seconds: u64,
    pub light_active_w: f64,
    pub light_standby_w: f64,
    pub fan_active_w: f64,
    pub fan_standby_w: f64,
    pub media_active_w: f64,
    pub media_standby_w: f64,
    pub device_estimates: Vec<DeviceEnergyEstimateConfig>,
    pub tariff_providers: Vec<EnergyTariffProviderConfig>,
    pub meter_links: Vec<EnergyMeterLinkConfig>,
    pub meter_setups: Vec<EnergyMeterSetupConfig>,
}

impl Default for EnergyConfig {
    fn default() -> Self {
        Self {
            estimate_unmetered: true,
            forecast_timezone: "UTC".into(),
            forecast_history_days: 56,
            sample_interval_seconds: 300,
            light_active_w: 9.0,
            light_standby_w: 0.4,
            fan_active_w: 35.0,
            fan_standby_w: 0.5,
            media_active_w: 15.0,
            media_standby_w: 2.0,
            device_estimates: Vec::new(),
            tariff_providers: Vec::new(),
            meter_links: Vec::new(),
            meter_setups: Vec::new(),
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

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub struct EnergyMeterLinkConfig {
    pub parent_device_id: Uuid,
    pub child_device_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct EnergyMeterSetupConfig {
    pub device_id: Uuid,
    pub placement: EnergyMeterPlacement,
    #[serde(default)]
    pub label: Option<String>,
}

pub(super) fn validate(config: &EnergyConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        config.forecast_timezone.parse::<chrono_tz::Tz>().is_ok(),
        "{}: energy.forecast_timezone must be an IANA timezone",
        path.display()
    );
    anyhow::ensure!(
        (7..=730).contains(&config.forecast_history_days),
        "{}: energy.forecast_history_days must be between 7 and 730",
        path.display()
    );
    anyhow::ensure!(
        (60..=3_600).contains(&config.sample_interval_seconds),
        "{}: energy.sample_interval_seconds must be between 60 and 3600",
        path.display()
    );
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
    tariff::validate(&config.tariff_providers, &config.forecast_timezone, path)?;
    validate_meter_links(&config.meter_links, path)?;
    validate_meter_setups(&config.meter_setups, path)?;
    Ok(())
}

fn validate_meter_setups(setups: &[EnergyMeterSetupConfig], path: &Path) -> Result<()> {
    let mut devices = HashSet::new();
    for setup in setups {
        anyhow::ensure!(
            devices.insert(setup.device_id),
            "{}: every energy meter can have only one setup",
            path.display()
        );
        anyhow::ensure!(
            setup
                .label
                .as_deref()
                .is_none_or(|label| !label.trim().is_empty() && label.len() <= 120),
            "{}: energy meter labels must be between 1 and 120 characters",
            path.display()
        );
    }
    Ok(())
}

fn validate_meter_links(links: &[EnergyMeterLinkConfig], path: &Path) -> Result<()> {
    let mut parents = HashMap::new();
    for link in links {
        anyhow::ensure!(
            link.parent_device_id != link.child_device_id
                && parents
                    .insert(link.child_device_id, link.parent_device_id)
                    .is_none(),
            "{}: every downstream energy meter must have one distinct parent",
            path.display()
        );
    }
    for child in parents.keys().copied() {
        let mut seen = HashSet::new();
        let mut current = child;
        while let Some(parent) = parents.get(&current).copied() {
            anyhow::ensure!(
                seen.insert(current),
                "{}: energy meter links cannot contain a cycle",
                path.display()
            );
            current = parent;
        }
    }
    Ok(())
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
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
        assert_eq!(config.forecast_timezone, "UTC");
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

    #[test]
    fn rejects_meter_cycles_and_multiple_parents() {
        let one = Uuid::new_v4();
        let two = Uuid::new_v4();
        let three = Uuid::new_v4();
        let config = EnergyConfig {
            meter_links: vec![
                EnergyMeterLinkConfig {
                    parent_device_id: one,
                    child_device_id: two,
                },
                EnergyMeterLinkConfig {
                    parent_device_id: three,
                    child_device_id: two,
                },
            ],
            ..EnergyConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());

        let config = EnergyConfig {
            meter_links: vec![
                EnergyMeterLinkConfig {
                    parent_device_id: one,
                    child_device_id: two,
                },
                EnergyMeterLinkConfig {
                    parent_device_id: two,
                    child_device_id: one,
                },
            ],
            ..EnergyConfig::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
