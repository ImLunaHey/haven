use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TuyaCloudIntegrationSettings {
    pub enabled: bool,
    pub region: String,
    pub access_id: String,
    pub access_secret_configured: bool,
    pub user_id: String,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) struct Update {
    pub enabled: bool,
    pub region: String,
    pub access_id: String,
    pub access_secret: Option<String>,
    pub user_id: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::TuyaCloudConfig) -> TuyaCloudIntegrationSettings {
    TuyaCloudIntegrationSettings {
        enabled: config.enabled,
        region: config.region.clone(),
        access_id: config.access_id.clone(),
        access_secret_configured: !config.access_secret.trim().is_empty(),
        user_id: config.user_id.clone(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(config: &mut config::TuyaCloudConfig, update: Update) {
    config.enabled = update.enabled;
    config.region = update.region.trim().to_owned();
    config.access_id = update.access_id.trim().to_owned();
    config.user_id = update.user_id.trim().to_owned();
    config.poll_seconds = update.poll_seconds;
    config.timeout_seconds = update.timeout_seconds;
    if let Some(access_secret) = update.access_secret {
        config.access_secret = access_secret.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_redacts_and_update_preserves_the_project_secret() {
        let mut config = config::TuyaCloudConfig {
            access_secret: "private-secret".into(),
            ..config::TuyaCloudConfig::default()
        };
        apply(
            &mut config,
            Update {
                enabled: true,
                region: " western_europe ".into(),
                access_id: " access-id ".into(),
                access_secret: None,
                user_id: " user-id ".into(),
                poll_seconds: 120,
                timeout_seconds: 15,
            },
        );
        assert_eq!(config.access_secret, "private-secret");
        let snapshot = snapshot(&config);
        assert!(snapshot.access_secret_configured);
        assert_eq!(snapshot.region, "western_europe");
        assert_eq!(snapshot.access_id, "access-id");
        assert_eq!(snapshot.user_id, "user-id");
    }
}
