use crate::config;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvIntegrationSettings {
    pub enabled: bool,
    pub python_command: String,
    pub helper_script: String,
    pub storage_path: String,
    #[ts(type = "number")]
    pub scan_seconds: u64,
    #[ts(type = "number")]
    pub search_seconds: u64,
}

pub(crate) fn snapshot(config: &config::AppleTvConfig) -> AppleTvIntegrationSettings {
    AppleTvIntegrationSettings {
        enabled: config.enabled,
        python_command: config.python_command.clone(),
        helper_script: config.helper_script.clone(),
        storage_path: config.storage_path.clone(),
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
    }
}

pub(crate) fn apply(config: &mut config::AppleTvConfig, settings: AppleTvIntegrationSettings) {
    config.enabled = settings.enabled;
    config.python_command = settings.python_command.trim().to_owned();
    config.helper_script = settings.helper_script.trim().to_owned();
    config.storage_path = settings.storage_path.trim().to_owned();
    config.scan_seconds = settings.scan_seconds;
    config.search_seconds = settings.search_seconds;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_helper_setting_hot_reloads() {
        let mut config = config::AppleTvConfig::default();
        apply(
            &mut config,
            AppleTvIntegrationSettings {
                enabled: true,
                python_command: " /opt/python ".into(),
                helper_script: " helper.py ".into(),
                storage_path: " private.json ".into(),
                scan_seconds: 60,
                search_seconds: 4,
            },
        );
        assert_eq!(config.python_command, "/opt/python");
        assert_eq!(config.scan_seconds, 60);
    }
}
