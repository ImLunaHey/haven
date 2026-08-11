use crate::{config::snmp_tracker::validate_trackers, domain::CapabilityKind};
use anyhow::{Context, Result};
use async_snmp::Oid;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SnmpConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<SnmpDeviceConfig>,
}

impl Default for SnmpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 5,
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SnmpDeviceConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub version: SnmpVersion,
    pub community: String,
    pub username: String,
    pub auth_protocol: Option<SnmpAuthProtocol>,
    pub auth_password: String,
    pub privacy_protocol: Option<SnmpPrivacyProtocol>,
    pub privacy_password: String,
    pub context_name: String,
    pub capabilities: Vec<SnmpCapabilityConfig>,
    pub trackers: Vec<super::SnmpTrackerConfig>,
}

impl Default for SnmpDeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            host: String::new(),
            port: 161,
            version: SnmpVersion::V2c,
            community: String::new(),
            username: String::new(),
            auth_protocol: None,
            auth_password: String::new(),
            privacy_protocol: None,
            privacy_password: String::new(),
            context_name: String::new(),
            capabilities: Vec::new(),
            trackers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SnmpVersion {
    V1,
    V2c,
    V3,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SnmpAuthProtocol {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SnmpPrivacyProtocol {
    Des,
    Des3,
    Aes128,
    Aes192,
    Aes256,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct SnmpCapabilityConfig {
    pub name: String,
    pub kind: CapabilityKind,
    pub oid: String,
    pub value_type: SnmpValueType,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default)]
    pub offset: f64,
    #[serde(default)]
    pub true_value: Option<String>,
    #[serde(default)]
    pub false_value: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub command: Option<SnmpCommandConfig>,
}

fn default_scale() -> f64 {
    1.0
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SnmpValueType {
    Number,
    Boolean,
    Text,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct SnmpCommandConfig {
    #[serde(default)]
    pub oid: Option<String>,
    pub value_type: SnmpWriteType,
    #[serde(default)]
    pub true_value: Option<String>,
    #[serde(default)]
    pub false_value: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SnmpWriteType {
    Integer,
    Integer32,
    Unsigned32,
    Counter32,
    Counter64,
    Gauge32,
    TimeTicks,
    IpAddress,
    ObjectIdentifier,
    OctetString,
    Opaque,
}

pub(super) fn validate(config: &SnmpConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds)
            && (1..=60).contains(&config.timeout_seconds)
            && config.devices.len() <= 128,
        "{}: SNMP poll_seconds must be 5..3600, timeout_seconds 1..60, and devices bounded to 128",
        path.display()
    );
    let mut ids = HashSet::new();
    for device in &config.devices {
        validate_device(device, &mut ids, path)?;
    }
    Ok(())
}

fn validate_device(
    device: &SnmpDeviceConfig,
    ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    let safe_id = !device.id.is_empty()
        && device.id.len() <= 80
        && device
            .id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'));
    anyhow::ensure!(
        safe_id
            && ids.insert(device.id.to_ascii_lowercase())
            && !device.name.trim().is_empty()
            && device.name.len() <= 100
            && !device.host.trim().is_empty()
            && device.host.len() <= 253
            && !device.host.chars().any(char::is_whitespace)
            && device.port > 0
            && device.capabilities.len() <= 128
            && !(device.capabilities.is_empty() && device.trackers.is_empty()),
        "{}: SNMP devices require a unique safe id, name, host, port and at least one capability or tracker",
        path.display()
    );
    validate_credentials(device, path)?;
    let mut names = HashSet::new();
    for capability in &device.capabilities {
        validate_capability(capability, &mut names, path)?;
        anyhow::ensure!(
            device.version != SnmpVersion::V1
                || capability
                    .command
                    .as_ref()
                    .is_none_or(|command| { command.value_type != SnmpWriteType::Counter64 }),
            "{}: SNMPv1 does not support Counter64 SET values",
            path.display()
        );
    }
    validate_trackers(&device.trackers, path)?;
    Ok(())
}

fn validate_credentials(device: &SnmpDeviceConfig, path: &Path) -> Result<()> {
    let valid = match device.version {
        SnmpVersion::V1 | SnmpVersion::V2c => {
            !device.community.is_empty()
                && device.community.len() <= 255
                && device.username.is_empty()
                && device.auth_protocol.is_none()
                && device.auth_password.is_empty()
                && device.privacy_protocol.is_none()
                && device.privacy_password.is_empty()
                && device.context_name.is_empty()
        }
        SnmpVersion::V3 => {
            let auth_complete = device.auth_protocol.is_some() == !device.auth_password.is_empty();
            let privacy_complete =
                device.privacy_protocol.is_some() == !device.privacy_password.is_empty();
            device.community.is_empty()
                && !device.username.is_empty()
                && device.username.len() <= 32
                && auth_complete
                && privacy_complete
                && (device.privacy_protocol.is_none() || device.auth_protocol.is_some())
                && device.auth_password.len() <= 255
                && device.privacy_password.len() <= 255
                && device.context_name.len() <= 255
        }
    };
    anyhow::ensure!(
        valid,
        "{}: SNMP credentials do not match the selected protocol/security level",
        path.display()
    );
    Ok(())
}

fn validate_capability(
    capability: &SnmpCapabilityConfig,
    names: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    validate_oid(&capability.oid).context("invalid SNMP state OID")?;
    let boolean_mapping = match capability.value_type {
        SnmpValueType::Boolean => capability
            .true_value
            .as_ref()
            .zip(capability.false_value.as_ref())
            .is_some_and(|(on, off)| !on.is_empty() && !off.is_empty() && on != off),
        _ => capability.true_value.is_none() && capability.false_value.is_none(),
    };
    let command_valid = capability.command.as_ref().is_none_or(|command| {
        let oid_valid = command
            .oid
            .as_deref()
            .is_none_or(|oid| validate_oid(oid).is_ok());
        let mapping_valid = match capability.value_type {
            SnmpValueType::Boolean => command
                .true_value
                .as_ref()
                .zip(command.false_value.as_ref())
                .is_some_and(|(on, off)| !on.is_empty() && !off.is_empty() && on != off),
            _ => command.true_value.is_none() && command.false_value.is_none(),
        };
        oid_valid && mapping_valid
    });
    anyhow::ensure!(
        !capability.name.trim().is_empty()
            && capability.name.len() <= 100
            && names.insert(capability.name.to_ascii_lowercase())
            && capability.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
            && capability.scale.is_finite()
            && capability.scale != 0.0
            && capability.offset.is_finite()
            && boolean_mapping
            && capability.options.len() <= 128
            && capability.options.iter().all(|option| option.len() <= 100)
            && command_valid,
        "{}: SNMP capabilities require a unique name, valid OID, finite transform, typed mapping and safe optional SET command",
        path.display()
    );
    Ok(())
}

fn validate_oid(value: &str) -> Result<()> {
    let oid = Oid::parse(value).context("could not parse OID")?;
    oid.validate().context("OID arcs are invalid")?;
    anyhow::ensure!(oid.len() >= 2, "OID must contain at least two arcs");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_v3_auth_priv_and_typed_writable_capabilities() {
        let config: Config = toml::from_str(
            r#"[snmp]
enabled = true

[[snmp.devices]]
id = "ups"
name = "Office UPS"
host = "10.0.0.20"
version = "v3"
username = "haven"
auth_protocol = "sha256"
auth_password = "auth-secret"
privacy_protocol = "aes128"
privacy_password = "privacy-secret"

[[snmp.devices.capabilities]]
name = "Load"
kind = "load_percentage"
oid = ".1.3.6.1.2.1.33.1.4.4.1.5.1"
value_type = "number"
unit = "%"

[[snmp.devices.capabilities]]
name = "Outlet"
kind = "switch"
oid = "1.3.6.1.4.1.9999.1.0"
value_type = "boolean"
true_value = "1"
false_value = "2"

[snmp.devices.capabilities.command]
value_type = "integer"
true_value = "1"
false_value = "2"
"#,
        )
        .expect("valid SNMP config shape");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_incomplete_security_and_invalid_oids() {
        let config: Config = toml::from_str(
            r#"[[snmp.devices]]
id = "ups"
name = "UPS"
host = "ups.local"
version = "v3"
username = "haven"
privacy_protocol = "aes128"
privacy_password = "secret"

[[snmp.devices.capabilities]]
name = "Load"
kind = "load_percentage"
oid = "3.0"
value_type = "number"
"#,
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}
