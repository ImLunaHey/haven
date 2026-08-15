use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub bridges: Vec<NukiBridgeSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiBridgeSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub token_configured: bool,
    pub callback_url: String,
    pub callback_secret_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiBridgeSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub token: Option<String>,
    pub callback_url: String,
    pub callback_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiBridgeCandidate {
    pub id: String,
    pub name: String,
    pub host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiAuthorizationInput {
    pub host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NukiAuthorizationResult {
    pub token: String,
}

pub(crate) fn snapshot(config: &config::NukiConfig) -> NukiIntegrationSettings {
    NukiIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        bridges: config
            .bridges
            .iter()
            .map(|bridge| NukiBridgeSettings {
                id: bridge.id.clone(),
                name: bridge.name.clone(),
                host: bridge.host.clone(),
                token_configured: !bridge.token.is_empty(),
                callback_url: bridge.callback_url.clone(),
                callback_secret_configured: !bridge.callback_secret.is_empty(),
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut config::NukiConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    bridges: Vec<NukiBridgeSettingsInput>,
) {
    let previous = config.bridges.clone();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.bridges = bridges
        .into_iter()
        .map(|bridge| {
            let existing = previous.iter().find(|candidate| candidate.id == bridge.id);
            let callback_url = bridge.callback_url.trim().to_owned();
            config::NukiBridgeConfig {
                id: bridge.id.trim().to_owned(),
                name: bridge.name.trim().to_owned(),
                host: bridge.host.trim().trim_end_matches('/').to_owned(),
                token: bridge
                    .token
                    .or_else(|| existing.map(|candidate| candidate.token.clone()))
                    .unwrap_or_default(),
                callback_secret: if callback_url.is_empty() {
                    String::new()
                } else {
                    bridge
                        .callback_secret
                        .or_else(|| existing.map(|candidate| candidate.callback_secret.clone()))
                        .unwrap_or_default()
                },
                callback_url,
            }
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_redacted_and_omission_preserves_them() {
        let mut config = config::NukiConfig {
            bridges: vec![config::NukiBridgeConfig {
                id: "hall".into(),
                name: "Hall".into(),
                host: "http://bridge.local:8080".into(),
                token: "token-private".into(),
                callback_url: "http://haven.local/api/integrations/nuki/callback/hall/0123456789abcdefghijklmn".into(),
                callback_secret: "0123456789abcdefghijklmn".into(),
            }],
            ..Default::default()
        };
        let settings = snapshot(&config);
        assert!(settings.bridges[0].token_configured);
        assert!(settings.bridges[0].callback_secret_configured);
        apply(
            &mut config,
            true,
            60,
            10,
            vec![NukiBridgeSettingsInput {
                id: "hall".into(),
                name: "Hall bridge".into(),
                host: "http://bridge.local:8080/".into(),
                token: None,
                callback_url: settings.bridges[0].callback_url.clone(),
                callback_secret: None,
            }],
        );
        assert_eq!(config.bridges[0].token, "token-private");
        assert_eq!(
            config.bridges[0].callback_secret,
            "0123456789abcdefghijklmn"
        );
        assert_eq!(config.bridges[0].host, "http://bridge.local:8080");
    }
}
