use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct TflConfig {
    pub enabled: bool,
    pub app_key: String,
    pub line_ids: Vec<String>,
    pub poll_seconds: u64,
}

impl Default for TflConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            app_key: String::new(),
            line_ids: DEFAULT_LINE_IDS.iter().map(ToString::to_string).collect(),
            poll_seconds: 30,
        }
    }
}

const DEFAULT_LINE_IDS: [&str; 20] = [
    "bakerloo",
    "central",
    "circle",
    "district",
    "dlr",
    "elizabeth",
    "hammersmith-city",
    "jubilee",
    "liberty",
    "lioness",
    "metropolitan",
    "mildmay",
    "northern",
    "piccadilly",
    "suffragette",
    "tram",
    "victoria",
    "waterloo-city",
    "weaver",
    "windrush",
];

pub(super) fn validate(config: &TflConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (15..=300).contains(&config.poll_seconds),
        "{}: tfl.poll_seconds must be between 15 and 300",
        path.display()
    );
    anyhow::ensure!(
        !config.enabled || !config.line_ids.is_empty(),
        "{}: tfl.line_ids must not be empty when enabled",
        path.display()
    );
    anyhow::ensure!(
        config.line_ids.len() <= 24,
        "{}: tfl.line_ids supports at most 24 lines",
        path.display()
    );
    let mut unique = HashSet::new();
    anyhow::ensure!(
        config
            .line_ids
            .iter()
            .all(|line| valid_line(line) && unique.insert(line.to_ascii_lowercase())),
        "{}: tfl.line_ids must contain unique TfL line identifiers",
        path.display()
    );
    anyhow::ensure!(
        config.app_key.len() <= 512 && !config.app_key.chars().any(char::is_control),
        "{}: tfl.app_key is invalid",
        path.display()
    );
    Ok(())
}

fn valid_line(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 50
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_bounded_and_cover_popular_rail_lines() {
        let config = TflConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.poll_seconds, 30);
        assert_eq!(config.line_ids.len(), 20);
        assert!(config.line_ids.contains(&"victoria".into()));
        assert!(config.line_ids.contains(&"windrush".into()));
        assert!(validate(&config, Path::new("test.toml")).is_ok());
    }

    #[test]
    fn enabled_service_requires_safe_unique_lines() {
        let mut config = TflConfig {
            enabled: true,
            ..TflConfig::default()
        };
        config.line_ids = vec!["victoria".into(), "victoria".into()];
        assert!(validate(&config, Path::new("test.toml")).is_err());
        config.line_ids = vec!["../victoria".into()];
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
