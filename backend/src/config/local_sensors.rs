use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct LocalSensorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub uptime: bool,
    pub local_ip: bool,
    pub cpu_speed: bool,
    pub season: bool,
    pub version: bool,
    pub season_type: SeasonTrackingType,
    pub worldclocks: Vec<WorldClockConfig>,
}

impl Default for LocalSensorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            uptime: true,
            local_ip: true,
            cpu_speed: true,
            season: true,
            version: true,
            season_type: SeasonTrackingType::Meteorological,
            worldclocks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeasonTrackingType {
    Meteorological,
    Astronomical,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct WorldClockConfig {
    pub id: String,
    pub name: String,
    pub timezone: String,
    pub format: String,
}

pub(super) fn validate(config: &LocalSensorConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: local_sensors.poll_seconds must be between 5 and 3600",
        path.display()
    );
    let mut ids = HashSet::new();
    for clock in &config.worldclocks {
        let safe_id = !clock.id.is_empty()
            && clock.id.len() <= 80
            && clock.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        anyhow::ensure!(
            safe_id
                && ids.insert(clock.id.to_ascii_lowercase())
                && !clock.name.trim().is_empty()
                && clock.name.len() <= 100
                && clock.timezone.parse::<chrono_tz::Tz>().is_ok()
                && !clock.format.is_empty()
                && clock.format.len() <= 100,
            "{}: world clocks require a unique safe id, name, IANA timezone and bounded format",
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
    fn accepts_valid_world_clock() {
        let config: Config = toml::from_str(
            r#"[local_sensors]
enabled = true
poll_seconds = 30

[[local_sensors.worldclocks]]
id = "sydney"
name = "Sydney"
timezone = "Australia/Sydney"
format = "%H:%M""#,
        )
        .expect("valid local sensor config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_unknown_timezone_and_duplicate_ids() {
        let invalid_zone: Config = toml::from_str(
            r#"[[local_sensors.worldclocks]]
id = "home"
name = "Home"
timezone = "Somewhere/Unknown"
format = "%H:%M""#,
        )
        .expect("valid TOML shape");
        assert!(invalid_zone.validate(Path::new("test.toml")).is_err());

        let duplicate: Config = toml::from_str(
            r#"[[local_sensors.worldclocks]]
id = "home"
name = "London"
timezone = "Europe/London"
format = "%H:%M"

[[local_sensors.worldclocks]]
id = "HOME"
name = "Duplicate"
timezone = "Europe/London"
format = "%H:%M""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }
}
