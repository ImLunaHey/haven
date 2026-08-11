use crate::config::{SnmpAuthProtocol, SnmpDeviceConfig, SnmpPrivacyProtocol, SnmpVersion};
use async_snmp::{Auth, AuthProtocol, PrivProtocol};

pub(super) fn authentication(device: &SnmpDeviceConfig) -> Auth {
    match device.version {
        SnmpVersion::V1 => Auth::v1(device.community.clone()),
        SnmpVersion::V2c => Auth::v2c(device.community.clone()),
        SnmpVersion::V3 => v3_authentication(device),
    }
}

fn v3_authentication(device: &SnmpDeviceConfig) -> Auth {
    let base = Auth::usm(device.username.clone());
    let configured = match (
        device.auth_protocol,
        device.privacy_protocol,
        device.auth_password.as_str(),
        device.privacy_password.as_str(),
    ) {
        (Some(auth), Some(privacy), auth_password, privacy_password) => base.auth_priv(
            auth_protocol(auth),
            auth_password,
            privacy_protocol(privacy),
            privacy_password,
        ),
        (Some(auth), None, auth_password, _) => base.auth(auth_protocol(auth), auth_password),
        _ => base,
    };
    let configured = if device.context_name.is_empty() {
        configured
    } else {
        configured.context_name(device.context_name.clone())
    };
    configured.into()
}

fn auth_protocol(protocol: SnmpAuthProtocol) -> AuthProtocol {
    match protocol {
        SnmpAuthProtocol::Md5 => AuthProtocol::Md5,
        SnmpAuthProtocol::Sha1 => AuthProtocol::Sha1,
        SnmpAuthProtocol::Sha224 => AuthProtocol::Sha224,
        SnmpAuthProtocol::Sha256 => AuthProtocol::Sha256,
        SnmpAuthProtocol::Sha384 => AuthProtocol::Sha384,
        SnmpAuthProtocol::Sha512 => AuthProtocol::Sha512,
    }
}

fn privacy_protocol(protocol: SnmpPrivacyProtocol) -> PrivProtocol {
    match protocol {
        SnmpPrivacyProtocol::Des => PrivProtocol::Des,
        SnmpPrivacyProtocol::Des3 => PrivProtocol::Des3,
        SnmpPrivacyProtocol::Aes128 => PrivProtocol::Aes128,
        SnmpPrivacyProtocol::Aes192 => PrivProtocol::Aes192,
        SnmpPrivacyProtocol::Aes256 => PrivProtocol::Aes256,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_snmp::message::SecurityLevel;

    #[test]
    fn creates_each_supported_security_level() {
        let v2 = SnmpDeviceConfig {
            version: SnmpVersion::V2c,
            community: "private".into(),
            ..SnmpDeviceConfig::default()
        };
        assert!(matches!(authentication(&v2), Auth::Community { .. }));

        let v3 = SnmpDeviceConfig {
            version: SnmpVersion::V3,
            username: "haven".into(),
            auth_protocol: Some(SnmpAuthProtocol::Sha256),
            auth_password: "authentication".into(),
            privacy_protocol: Some(SnmpPrivacyProtocol::Aes256),
            privacy_password: "privacy-password".into(),
            ..SnmpDeviceConfig::default()
        };
        let Auth::Usm(config) = authentication(&v3) else {
            panic!("expected USM authentication");
        };
        assert_eq!(config.security_level(), SecurityLevel::AuthPriv);
    }
}
