use std::{collections::HashSet, net::IpAddr, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct BoschShcConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub long_poll_seconds: u64,
    pub controllers: Vec<BoschShcControllerConfig>,
}

impl Default for BoschShcConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 300,
            timeout_seconds: 15,
            long_poll_seconds: 30,
            controllers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct BoschShcControllerConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub client_certificate: String,
    pub client_private_key: String,
}

pub(super) fn validate(config: &BoschShcConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (60..=3_600).contains(&config.poll_seconds),
        "{}: bosch_shc.poll_seconds must be between 60 and 3600",
        path.display()
    );
    anyhow::ensure!(
        (1..=60).contains(&config.timeout_seconds),
        "{}: bosch_shc.timeout_seconds must be between 1 and 60",
        path.display()
    );
    anyhow::ensure!(
        (5..=60).contains(&config.long_poll_seconds),
        "{}: bosch_shc.long_poll_seconds must be between 5 and 60",
        path.display()
    );
    let mut ids = HashSet::new();
    let mut hosts = HashSet::new();
    for controller in &config.controllers {
        validate_controller(controller, path)?;
        anyhow::ensure!(
            ids.insert(controller.id.to_ascii_lowercase()),
            "{}: Bosch controller ids must be unique",
            path.display()
        );
        anyhow::ensure!(
            hosts.insert(controller.host.clone()),
            "{}: Bosch controller addresses must be unique",
            path.display()
        );
        if config.enabled {
            anyhow::ensure!(
                !controller.name.trim().is_empty()
                    && !controller.client_certificate.is_empty()
                    && !controller.client_private_key.is_empty(),
                "{}: enabled Bosch controller {} must be paired",
                path.display(),
                controller.id
            );
        }
    }
    if config.enabled {
        anyhow::ensure!(
            !config.controllers.is_empty(),
            "{}: enabled Bosch Smart Home requires a paired controller",
            path.display()
        );
    }
    Ok(())
}

fn validate_controller(controller: &BoschShcControllerConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !controller.id.is_empty()
            && controller.id.len() <= 64
            && controller
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')),
        "{}: Bosch controller ids must use 1-64 ASCII letters, digits, hyphens or underscores",
        path.display()
    );
    anyhow::ensure!(
        !controller.name.chars().any(char::is_control) && controller.name.len() <= 128,
        "{}: Bosch controller {} name is invalid",
        path.display(),
        controller.id
    );
    let address: IpAddr = controller.host.parse().map_err(|_| {
        anyhow::anyhow!(
            "{}: Bosch controller {} address must be a local IP address",
            path.display(),
            controller.id
        )
    })?;
    anyhow::ensure!(
        is_local(address),
        "{}: Bosch controller {} address must be private or link-local",
        path.display(),
        controller.id
    );
    for (field, value) in [
        ("client_certificate", &controller.client_certificate),
        ("client_private_key", &controller.client_private_key),
    ] {
        anyhow::ensure!(
            value.len() <= 16_384 && !value.contains('\0'),
            "{}: Bosch controller {} {field} is invalid",
            path.display(),
            controller.id
        );
    }
    anyhow::ensure!(
        controller.client_certificate.is_empty() == controller.client_private_key.is_empty(),
        "{}: Bosch controller {} certificate and private key must be configured together",
        path.display(),
        controller.id
    );
    Ok(())
}

pub(crate) fn is_local(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(ip) => ip.is_private() || ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controller() -> BoschShcControllerConfig {
        BoschShcControllerConfig {
            id: "home".into(),
            name: "Home controller".into(),
            host: "192.168.1.20".into(),
            client_certificate: "certificate".into(),
            client_private_key: "private-key".into(),
        }
    }

    #[test]
    fn enabled_controllers_must_be_paired_and_local() {
        let config = BoschShcConfig {
            enabled: true,
            controllers: vec![controller()],
            ..Default::default()
        };
        assert!(validate(&config, Path::new("test.toml")).is_ok());
        let mut public = config.clone();
        public.controllers[0].host = "8.8.8.8".into();
        assert!(validate(&public, Path::new("test.toml")).is_err());
    }

    #[test]
    fn credentials_must_be_configured_as_a_pair() {
        let mut config = BoschShcConfig {
            controllers: vec![controller()],
            ..Default::default()
        };
        config.controllers[0].client_private_key.clear();
        assert!(validate(&config, Path::new("test.toml")).is_err());
    }
}
