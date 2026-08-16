use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BoschShcIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    #[ts(type = "number")]
    pub long_poll_seconds: u64,
    pub controllers: Vec<BoschShcControllerSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BoschShcControllerSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BoschShcControllerSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BoschShcControllerCandidate {
    pub id: String,
    pub name: String,
    pub host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct BoschShcPairingInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub system_password: String,
}

pub(crate) fn snapshot(config: &config::BoschShcConfig) -> BoschShcIntegrationSettings {
    BoschShcIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        long_poll_seconds: config.long_poll_seconds,
        controllers: config
            .controllers
            .iter()
            .map(|controller| BoschShcControllerSettings {
                id: controller.id.clone(),
                name: controller.name.clone(),
                host: controller.host.clone(),
                paired: !controller.client_certificate.is_empty()
                    && !controller.client_private_key.is_empty(),
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut config::BoschShcConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    long_poll_seconds: u64,
    controllers: Vec<BoschShcControllerSettingsInput>,
) {
    let previous = config.controllers.clone();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.long_poll_seconds = long_poll_seconds;
    config.controllers = controllers
        .into_iter()
        .map(|controller| {
            let existing = previous
                .iter()
                .find(|candidate| candidate.id == controller.id);
            config::BoschShcControllerConfig {
                id: controller.id.trim().into(),
                name: controller.name.trim().into(),
                host: controller.host.trim().into(),
                client_certificate: existing
                    .map(|value| value.client_certificate.clone())
                    .unwrap_or_default(),
                client_private_key: existing
                    .map(|value| value.client_private_key.clone())
                    .unwrap_or_default(),
            }
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_redacted_and_preserved_by_settings_updates() {
        let mut config = config::BoschShcConfig {
            controllers: vec![config::BoschShcControllerConfig {
                id: "home".into(),
                name: "Home".into(),
                host: "192.168.1.2".into(),
                client_certificate: "private-cert".into(),
                client_private_key: "private-key".into(),
            }],
            ..Default::default()
        };
        let public = snapshot(&config);
        assert!(public.controllers[0].paired);
        let serialized = serde_json::to_string(&public).unwrap();
        assert!(!serialized.contains("private-cert"));
        apply(
            &mut config,
            true,
            300,
            15,
            30,
            vec![BoschShcControllerSettingsInput {
                id: "home".into(),
                name: "House".into(),
                host: "192.168.1.2".into(),
            }],
        );
        assert_eq!(config.controllers[0].client_private_key, "private-key");
        assert_eq!(config.controllers[0].name, "House");
    }
}
