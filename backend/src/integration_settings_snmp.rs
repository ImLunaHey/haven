use crate::{
    config::{
        SnmpAuthProtocol, SnmpCapabilityConfig, SnmpCommandConfig, SnmpConfig, SnmpDeviceConfig,
        SnmpPrivacyProtocol, SnmpValueType, SnmpVersion, SnmpWriteType,
    },
    domain::CapabilityKind,
    integration_settings_snmp_tracker::{self, SnmpTrackerSettings},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct SnmpIntegrationSettings {
    pub enabled: bool,
    #[ts(type = "number")]
    pub poll_seconds: u64,
    #[ts(type = "number")]
    pub timeout_seconds: u64,
    pub devices: Vec<SnmpDeviceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct SnmpDeviceSettings {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub version: SnmpVersion,
    pub community_configured: bool,
    pub username: String,
    pub auth_protocol: Option<SnmpAuthProtocol>,
    pub auth_password_configured: bool,
    pub privacy_protocol: Option<SnmpPrivacyProtocol>,
    pub privacy_password_configured: bool,
    pub context_name: String,
    pub capabilities: Vec<SnmpCapabilitySettings>,
    pub trackers: Vec<SnmpTrackerSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct SnmpDeviceSettingsInput {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub version: SnmpVersion,
    pub community: Option<String>,
    pub username: String,
    pub auth_protocol: Option<SnmpAuthProtocol>,
    pub auth_password: Option<String>,
    pub privacy_protocol: Option<SnmpPrivacyProtocol>,
    pub privacy_password: Option<String>,
    pub context_name: String,
    pub capabilities: Vec<SnmpCapabilitySettings>,
    pub trackers: Vec<SnmpTrackerSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct SnmpCapabilitySettings {
    pub name: String,
    pub kind: CapabilityKind,
    pub oid: String,
    pub value_type: SnmpValueType,
    pub unit: Option<String>,
    pub scale: f64,
    pub offset: f64,
    pub true_value: Option<String>,
    pub false_value: Option<String>,
    pub options: Vec<String>,
    pub command: Option<SnmpCommandSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SnmpCommandSettings {
    pub oid: Option<String>,
    pub value_type: SnmpWriteType,
    pub true_value: Option<String>,
    pub false_value: Option<String>,
}

pub(crate) fn snapshot(config: &SnmpConfig) -> SnmpIntegrationSettings {
    SnmpIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| SnmpDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                port: device.port,
                version: device.version,
                community_configured: !device.community.is_empty(),
                username: device.username.clone(),
                auth_protocol: device.auth_protocol,
                auth_password_configured: !device.auth_password.is_empty(),
                privacy_protocol: device.privacy_protocol,
                privacy_password_configured: !device.privacy_password.is_empty(),
                context_name: device.context_name.clone(),
                capabilities: device
                    .capabilities
                    .iter()
                    .map(capability_snapshot)
                    .collect(),
                trackers: device
                    .trackers
                    .iter()
                    .map(integration_settings_snmp_tracker::snapshot)
                    .collect(),
            })
            .collect(),
    }
}

pub(crate) fn apply(
    config: &mut SnmpConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<SnmpDeviceSettingsInput>,
) {
    let secrets = config
        .devices
        .iter()
        .map(|device| {
            (
                device.id.clone(),
                (
                    device.community.clone(),
                    device.auth_password.clone(),
                    device.privacy_password.clone(),
                ),
            )
        })
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| {
            let previous = secrets.get(&device.id);
            let is_v3 = device.version == SnmpVersion::V3;
            let community = if is_v3 {
                String::new()
            } else {
                device.community.unwrap_or_else(|| {
                    previous
                        .map(|secrets| secrets.0.clone())
                        .unwrap_or_default()
                })
            };
            let auth_password = if is_v3 && device.auth_protocol.is_some() {
                device.auth_password.unwrap_or_else(|| {
                    previous
                        .map(|secrets| secrets.1.clone())
                        .unwrap_or_default()
                })
            } else {
                String::new()
            };
            let privacy_password = if is_v3 && device.privacy_protocol.is_some() {
                device.privacy_password.unwrap_or_else(|| {
                    previous
                        .map(|secrets| secrets.2.clone())
                        .unwrap_or_default()
                })
            } else {
                String::new()
            };
            SnmpDeviceConfig {
                id: device.id.trim().into(),
                name: device.name.trim().into(),
                host: device.host.trim().into(),
                port: device.port,
                version: device.version,
                community,
                username: is_v3
                    .then(|| device.username.trim().into())
                    .unwrap_or_default(),
                auth_protocol: is_v3.then_some(device.auth_protocol).flatten(),
                auth_password,
                privacy_protocol: is_v3.then_some(device.privacy_protocol).flatten(),
                privacy_password,
                context_name: is_v3
                    .then(|| device.context_name.trim().into())
                    .unwrap_or_default(),
                capabilities: device
                    .capabilities
                    .into_iter()
                    .map(capability_config)
                    .collect(),
                trackers: device
                    .trackers
                    .into_iter()
                    .map(integration_settings_snmp_tracker::config)
                    .collect(),
            }
        })
        .collect();
}

fn capability_snapshot(capability: &SnmpCapabilityConfig) -> SnmpCapabilitySettings {
    SnmpCapabilitySettings {
        name: capability.name.clone(),
        kind: capability.kind.clone(),
        oid: capability.oid.clone(),
        value_type: capability.value_type,
        unit: capability.unit.clone(),
        scale: capability.scale,
        offset: capability.offset,
        true_value: capability.true_value.clone(),
        false_value: capability.false_value.clone(),
        options: capability.options.clone(),
        command: capability
            .command
            .as_ref()
            .map(|command| SnmpCommandSettings {
                oid: command.oid.clone(),
                value_type: command.value_type,
                true_value: command.true_value.clone(),
                false_value: command.false_value.clone(),
            }),
    }
}

fn capability_config(capability: SnmpCapabilitySettings) -> SnmpCapabilityConfig {
    SnmpCapabilityConfig {
        name: capability.name.trim().into(),
        kind: capability.kind,
        oid: capability.oid.trim().into(),
        value_type: capability.value_type,
        unit: capability
            .unit
            .map(|unit| unit.trim().into())
            .filter(|unit: &String| !unit.is_empty()),
        scale: capability.scale,
        offset: capability.offset,
        true_value: capability.true_value,
        false_value: capability.false_value,
        options: capability.options,
        command: capability.command.map(|command| SnmpCommandConfig {
            oid: command
                .oid
                .map(|oid| oid.trim().into())
                .filter(|oid: &String| !oid.is_empty()),
            value_type: command.value_type,
            true_value: command.true_value,
            false_value: command.false_value,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_redact_and_updates_preserve_secrets() {
        let mut config = SnmpConfig {
            devices: vec![SnmpDeviceConfig {
                id: "ups".into(),
                name: "UPS".into(),
                host: "ups.local".into(),
                community: "private".into(),
                capabilities: vec![],
                trackers: vec![],
                ..SnmpDeviceConfig::default()
            }],
            ..SnmpConfig::default()
        };
        let snapshot = snapshot(&config);
        assert!(snapshot.devices[0].community_configured);
        apply(
            &mut config,
            true,
            15,
            3,
            vec![SnmpDeviceSettingsInput {
                id: "ups".into(),
                name: "Office UPS".into(),
                host: "10.0.0.20".into(),
                port: 161,
                version: SnmpVersion::V2c,
                community: None,
                username: String::new(),
                auth_protocol: None,
                auth_password: None,
                privacy_protocol: None,
                privacy_password: None,
                context_name: String::new(),
                capabilities: vec![],
                trackers: vec![],
            }],
        );
        assert_eq!(config.devices[0].community, "private");
        assert_eq!(config.devices[0].name, "Office UPS");
    }

    #[test]
    fn changing_security_level_drops_incompatible_secrets() {
        let mut config = SnmpConfig {
            devices: vec![SnmpDeviceConfig {
                id: "ups".into(),
                name: "UPS".into(),
                host: "ups.local".into(),
                version: SnmpVersion::V3,
                username: "haven".into(),
                auth_protocol: Some(SnmpAuthProtocol::Sha256),
                auth_password: "authentication".into(),
                privacy_protocol: Some(SnmpPrivacyProtocol::Aes128),
                privacy_password: "encryption".into(),
                capabilities: vec![],
                trackers: vec![],
                ..SnmpDeviceConfig::default()
            }],
            ..SnmpConfig::default()
        };

        apply(
            &mut config,
            false,
            30,
            5,
            vec![SnmpDeviceSettingsInput {
                id: "ups".into(),
                name: "UPS".into(),
                host: "ups.local".into(),
                port: 161,
                version: SnmpVersion::V2c,
                community: Some("public".into()),
                username: "ignored".into(),
                auth_protocol: Some(SnmpAuthProtocol::Sha256),
                auth_password: None,
                privacy_protocol: Some(SnmpPrivacyProtocol::Aes128),
                privacy_password: None,
                context_name: "ignored".into(),
                capabilities: vec![],
                trackers: vec![],
            }],
        );

        let device = &config.devices[0];
        assert_eq!(device.community, "public");
        assert!(device.username.is_empty());
        assert_eq!(device.auth_protocol, None);
        assert!(device.auth_password.is_empty());
        assert_eq!(device.privacy_protocol, None);
        assert!(device.privacy_password.is_empty());
        assert!(device.context_name.is_empty());
    }
}
