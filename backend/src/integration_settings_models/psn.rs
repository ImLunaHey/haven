use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct PsnIntegrationSettings {
    pub enabled: bool,
    pub npsso_configured: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
}

pub(crate) fn snapshot(config: &config::PsnConfig) -> PsnIntegrationSettings {
    PsnIntegrationSettings {
        enabled: config.enabled,
        npsso_configured: !config.npsso.trim().is_empty(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

pub(crate) fn apply(
    config: &mut config::PsnConfig,
    enabled: bool,
    npsso: Option<String>,
    poll_seconds: u64,
    timeout_seconds: u64,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    if let Some(npsso) = npsso {
        config.npsso = npsso.trim().to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_redact_the_npsso_credential() {
        let config = config::PsnConfig {
            npsso: "private-npsso-credential".into(),
            ..config::PsnConfig::default()
        };
        assert_eq!(
            snapshot(&config),
            PsnIntegrationSettings {
                enabled: false,
                npsso_configured: true,
                poll_seconds: 60,
                timeout_seconds: 15,
            }
        );
    }

    #[test]
    fn omitted_credentials_preserve_the_stored_secret() {
        let mut config = config::PsnConfig {
            npsso: "private-npsso-credential".into(),
            ..config::PsnConfig::default()
        };
        apply(&mut config, true, None, 120, 20);
        assert_eq!(config.npsso, "private-npsso-credential");
        assert!(config.enabled);
        assert_eq!(config.poll_seconds, 120);
    }

    #[test]
    fn explicit_empty_credentials_clear_the_stored_secret() {
        let mut config = config::PsnConfig {
            npsso: "private-npsso-credential".into(),
            ..config::PsnConfig::default()
        };
        apply(&mut config, false, Some("  ".into()), 60, 15);
        assert!(config.npsso.is_empty());
    }
}
