use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TflIntegrationSettings {
    pub enabled: bool,
    pub app_key_configured: bool,
    pub line_ids: Vec<String>,
    #[ts(type = "number")]
    pub poll_seconds: u64,
}

pub(crate) fn snapshot(config: &config::TflConfig) -> TflIntegrationSettings {
    TflIntegrationSettings {
        enabled: config.enabled,
        app_key_configured: !config.app_key.trim().is_empty(),
        line_ids: config.line_ids.clone(),
        poll_seconds: config.poll_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::TflConfig,
    enabled: bool,
    app_key: Option<String>,
    line_ids: Vec<String>,
    poll_seconds: u64,
) {
    config.enabled = enabled;
    config.line_ids = line_ids
        .into_iter()
        .map(|line| line.trim().to_ascii_lowercase())
        .filter(|line| !line.is_empty())
        .collect();
    config.poll_seconds = poll_seconds;
    if let Some(app_key) = app_key {
        config.app_key = app_key.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_a_stored_key_and_normalizes_lines() {
        let mut config = config::TflConfig {
            app_key: "private-key".into(),
            ..config::TflConfig::default()
        };
        apply(
            &mut config,
            true,
            None,
            vec![" Victoria ".into(), "CENTRAL".into()],
            30,
        );
        assert_eq!(config.app_key, "private-key");
        assert_eq!(config.line_ids, ["victoria", "central"]);
        assert!(snapshot(&config).app_key_configured);
    }
}
