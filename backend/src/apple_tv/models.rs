use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvServiceInfo {
    pub protocol: String,
    pub identifier: Option<String>,
    pub port: u16,
    pub pairing: String,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvDevice {
    pub identifier: String,
    pub identifiers: Vec<String>,
    pub name: String,
    pub address: String,
    pub model: String,
    pub model_id: Option<String>,
    pub operating_system: String,
    pub version: Option<String>,
    pub build: Option<String>,
    pub mac: Option<String>,
    pub deep_sleep: bool,
    pub services: Vec<AppleTvServiceInfo>,
    pub required_pairing_protocols: Vec<String>,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvState {
    #[serde(flatten)]
    pub device: AppleTvDevice,
    pub available: bool,
    pub power: Option<String>,
    pub playback: String,
    pub media_type: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub series_name: Option<String>,
    pub position_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    pub app_name: Option<String>,
    pub app_identifier: Option<String>,
    pub volume: Option<f64>,
    pub apps: Vec<AppleTvApp>,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvApp {
    pub name: String,
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AppleTvControllerStatus {
    Disabled,
    Starting,
    Discovering,
    Ready,
    Degraded,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AppleTvControllerState {
    pub enabled: bool,
    pub status: AppleTvControllerStatus,
    pub detail: String,
    pub devices: Vec<AppleTvDevice>,
}

impl AppleTvControllerState {
    pub(super) fn disabled() -> Self {
        Self {
            enabled: false,
            status: AppleTvControllerStatus::Disabled,
            detail: "Enable Apple TV to discover local Apple media devices.".into(),
            devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct AppleTvPairStartInput {
    pub identifier: String,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvPairStartResult {
    pub session_id: String,
    pub protocol: String,
    pub device_provides_pin: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct AppleTvPairFinishInput {
    pub session_id: String,
    pub pin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvPairFinishResult {
    pub paired: bool,
    pub remaining_protocols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppleTvForgetInput {
    pub identifier: String,
}

impl From<&haven_apple_tv::Device> for AppleTvDevice {
    fn from(device: &haven_apple_tv::Device) -> Self {
        let services = device
            .services
            .iter()
            .map(|service| AppleTvServiceInfo {
                protocol: service.protocol.as_str().into(),
                identifier: service.identifier.clone(),
                port: service.port,
                pairing: match service.pairing {
                    haven_apple_tv::PairingRequirement::Mandatory => "mandatory",
                    haven_apple_tv::PairingRequirement::NotNeeded => "not_needed",
                    haven_apple_tv::PairingRequirement::Disabled => "disabled",
                    haven_apple_tv::PairingRequirement::Unsupported => "unsupported",
                }
                .into(),
                paired: service.paired,
            })
            .collect::<Vec<_>>();
        let required_pairing_protocols: Vec<String> = services
            .iter()
            .filter(|service| {
                service.protocol == "companion" && service.pairing == "mandatory" && !service.paired
            })
            .map(|service| service.protocol.clone())
            .collect();
        Self {
            identifier: device.identifier.clone(),
            identifiers: device.identifiers.clone(),
            name: device.name.clone(),
            address: device.address.to_string(),
            model: device.model.clone(),
            model_id: device.model_id.clone(),
            operating_system: device.operating_system.clone(),
            version: device.version.clone(),
            build: None,
            mac: device.mac.clone(),
            deep_sleep: false,
            services,
            paired: required_pairing_protocols.is_empty(),
            required_pairing_protocols,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_status_is_derived_from_native_services() {
        let device = haven_apple_tv::Device {
            identifier: "tv".into(),
            identifiers: vec!["tv".into()],
            name: "Lounge".into(),
            address: "10.0.0.37".parse().expect("address"),
            model: "Apple TV".into(),
            model_id: None,
            operating_system: "tvos".into(),
            version: None,
            mac: None,
            services: vec![haven_apple_tv::Service {
                protocol: haven_apple_tv::Protocol::Companion,
                identifier: Some("tv".into()),
                port: 49152,
                pairing: haven_apple_tv::PairingRequirement::Mandatory,
                paired: true,
            }],
        };
        let mapped = AppleTvDevice::from(&device);
        assert!(mapped.paired);
        assert!(mapped.required_pairing_protocols.is_empty());
    }

    #[test]
    fn fresh_pairing_requests_only_the_natively_supported_remote_role() {
        let device = haven_apple_tv::Device {
            identifier: "tv".into(),
            identifiers: vec!["tv".into()],
            name: "Lounge".into(),
            address: "10.0.0.37".parse().expect("address"),
            model: "Apple TV".into(),
            model_id: None,
            operating_system: "tvos".into(),
            version: None,
            mac: None,
            services: vec![
                haven_apple_tv::Service {
                    protocol: haven_apple_tv::Protocol::Companion,
                    identifier: Some("remote".into()),
                    port: 49_152,
                    pairing: haven_apple_tv::PairingRequirement::Mandatory,
                    paired: false,
                },
                haven_apple_tv::Service {
                    protocol: haven_apple_tv::Protocol::AirPlay,
                    identifier: Some("airplay".into()),
                    port: 7_000,
                    pairing: haven_apple_tv::PairingRequirement::Mandatory,
                    paired: false,
                },
            ],
        };
        let mapped = AppleTvDevice::from(&device);
        assert_eq!(mapped.required_pairing_protocols, ["companion"]);
        assert!(!mapped.paired);
    }
}
