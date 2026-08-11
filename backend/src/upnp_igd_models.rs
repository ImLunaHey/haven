use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum UpnpPortProtocol {
    Tcp,
    Udp,
}

impl UpnpPortProtocol {
    pub(crate) fn as_igd(self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpnpPortMapping {
    pub remote_host: Option<String>,
    pub external_port: u16,
    pub protocol: UpnpPortProtocol,
    pub internal_port: u16,
    pub internal_client: String,
    pub enabled: bool,
    pub description: String,
    pub lease_seconds: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpnpGateway {
    pub id: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub external_address: Option<String>,
    pub local_address: Option<String>,
    pub mappings: Vec<UpnpPortMapping>,
    pub mappings_truncated: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpnpGatewayOverview {
    pub status: String,
    pub gateways: Vec<UpnpGateway>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpnpPortMappingInput {
    pub remote_host: Option<String>,
    pub external_port: u16,
    pub protocol: UpnpPortProtocol,
    pub internal_port: u16,
    pub internal_client: String,
    pub enabled: bool,
    pub description: String,
    pub lease_seconds: u32,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DeleteUpnpPortMappingInput {
    pub remote_host: Option<String>,
    pub external_port: u16,
    pub protocol: UpnpPortProtocol,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_uses_igd_wire_names_without_leaking_them_to_json() {
        assert_eq!(UpnpPortProtocol::Tcp.as_igd(), "TCP");
        assert_eq!(
            serde_json::to_string(&UpnpPortProtocol::Udp).expect("serialize"),
            "\"udp\""
        );
    }
}
