use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WeatherConfig {
    pub enabled: bool,
    pub provider: String,
    pub poll_seconds: u64,
    pub user_agent: String,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "open_meteo".into(),
            poll_seconds: 900,
            user_agent: concat!(
                "Haven/",
                env!("CARGO_PKG_VERSION"),
                " (+https://github.com/imlunahey/home-automation)"
            )
            .into(),
        }
    }
}

pub(super) fn validate(config: &WeatherConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        matches!(config.provider.as_str(), "open_meteo" | "met_no")
            && (300..=86_400).contains(&config.poll_seconds),
        "{}: weather requires provider open_meteo or met_no and a poll interval between 300 and 86400 seconds",
        path.display()
    );
    if config.provider == "met_no" {
        anyhow::ensure!(
            (10..=200).contains(&config.user_agent.len())
                && (config.user_agent.contains("http") || config.user_agent.contains('@')),
            "{}: weather.user_agent must identify the Met.no client with a URL or contact address",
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
    fn accepts_supported_providers_and_bounded_polling() {
        let valid = Config::default();
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let unsupported: Config =
            toml::from_str("[weather]\nprovider = 'unknown'").expect("valid TOML shape");
        assert!(unsupported.validate(Path::new("test.toml")).is_err());

        let too_frequent: Config =
            toml::from_str("[weather]\npoll_seconds = 299").expect("valid TOML shape");
        assert!(too_frequent.validate(Path::new("test.toml")).is_err());

        let met: Config = toml::from_str(
            "[weather]\nprovider = 'met_no'\nuser_agent = 'Haven/1 (+https://haven.example)'",
        )
        .expect("valid TOML shape");
        assert!(met.validate(Path::new("test.toml")).is_ok());
    }
}
