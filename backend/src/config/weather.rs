use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WeatherConfig {
    pub enabled: bool,
    pub provider: String,
    pub poll_seconds: u64,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "open_meteo".into(),
            poll_seconds: 900,
        }
    }
}

pub(super) fn validate(config: &WeatherConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        config.provider == "open_meteo" && (300..=86_400).contains(&config.poll_seconds),
        "{}: weather requires provider open_meteo and a poll interval between 300 and 86400 seconds",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn only_accepts_supported_provider_and_bounded_polling() {
        let valid = Config::default();
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let unsupported: Config =
            toml::from_str("[weather]\nprovider = 'unknown'").expect("valid TOML shape");
        assert!(unsupported.validate(Path::new("test.toml")).is_err());

        let too_frequent: Config =
            toml::from_str("[weather]\npoll_seconds = 299").expect("valid TOML shape");
        assert!(too_frequent.validate(Path::new("test.toml")).is_err());
    }
}
