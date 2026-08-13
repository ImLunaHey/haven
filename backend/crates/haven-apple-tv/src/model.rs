use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Companion,
    AirPlay,
    Raop,
}

impl Protocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Companion => "companion",
            Self::AirPlay => "airplay",
            Self::Raop => "raop",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PairingRequirement {
    Mandatory,
    NotNeeded,
    Disabled,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Service {
    pub protocol: Protocol,
    pub identifier: Option<String>,
    pub port: u16,
    pub pairing: PairingRequirement,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Device {
    pub identifier: String,
    pub identifiers: Vec<String>,
    pub name: String,
    pub address: IpAddr,
    pub model: String,
    pub model_id: Option<String>,
    pub operating_system: String,
    pub version: Option<String>,
    pub mac: Option<String>,
    pub services: Vec<Service>,
}

impl Device {
    pub fn service(&self, protocol: Protocol) -> Option<&Service> {
        self.services
            .iter()
            .find(|service| service.protocol == protocol)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct App {
    pub name: String,
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub power: Option<String>,
    pub volume: Option<f64>,
    pub apps: Vec<App>,
}
