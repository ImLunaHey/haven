use crate::config::MatterConfig;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub discovery_seconds: u64,
    pub production_attestation: bool,
    pub allow_test_roots: bool,
    pub paa_roots: String,
    pub cd_roots: String,
    pub paa_roots_configured: bool,
    pub cd_roots_configured: bool,
    pub thread_credentials_configured: bool,
    pub wifi_credentials_configured: bool,
}

pub(crate) struct MatterSecrets {
    pub(crate) paa_roots: Option<String>,
    pub(crate) cd_roots: Option<String>,
    pub(crate) thread_dataset_hex: Option<String>,
    pub(crate) wifi_ssid: Option<String>,
    pub(crate) wifi_password: Option<String>,
}

pub(crate) fn snapshot(config: &MatterConfig) -> MatterIntegrationSettings {
    MatterIntegrationSettings {
        enabled: config.enabled,
        discovery_seconds: config.discovery_seconds,
        production_attestation: !config.allow_test_roots
            && !config.paa_roots.trim().is_empty()
            && !config.cd_roots.trim().is_empty(),
        allow_test_roots: config.allow_test_roots,
        paa_roots: config.paa_roots.clone(),
        cd_roots: config.cd_roots.clone(),
        paa_roots_configured: !config.paa_roots.trim().is_empty(),
        cd_roots_configured: !config.cd_roots.trim().is_empty(),
        thread_credentials_configured: !config.thread_dataset_hex.trim().is_empty(),
        wifi_credentials_configured: !config.wifi_ssid.trim().is_empty(),
    }
}

pub(crate) fn apply(
    config: &mut MatterConfig,
    enabled: bool,
    discovery_seconds: u64,
    allow_test_roots: bool,
    secrets: MatterSecrets,
) {
    config.enabled = enabled;
    config.discovery_seconds = discovery_seconds;
    config.allow_test_roots = allow_test_roots;
    if let Some(value) = secrets.paa_roots {
        config.paa_roots = value.trim().to_owned();
    }
    if let Some(value) = secrets.cd_roots {
        config.cd_roots = value.trim().to_owned();
    }
    if let Some(value) = secrets.thread_dataset_hex {
        config.thread_dataset_hex = value.trim().to_owned();
    }
    if let Some(value) = secrets.wifi_ssid {
        config.wifi_ssid = value.trim().to_owned();
    }
    if let Some(value) = secrets.wifi_password {
        config.wifi_password = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitted_secrets_are_preserved() {
        let mut config = MatterConfig {
            paa_roots: "paa".into(),
            cd_roots: "cd".into(),
            thread_dataset_hex: "aabb".into(),
            wifi_ssid: "Home".into(),
            wifi_password: "secret".into(),
            ..MatterConfig::default()
        };
        apply(
            &mut config,
            true,
            7,
            false,
            MatterSecrets {
                paa_roots: None,
                cd_roots: None,
                thread_dataset_hex: None,
                wifi_ssid: None,
                wifi_password: None,
            },
        );
        assert_eq!(config.paa_roots, "paa");
        assert_eq!(config.discovery_seconds, 7);
        assert_eq!(config.thread_dataset_hex, "aabb");
        assert_eq!(config.wifi_password, "secret");
    }
}
