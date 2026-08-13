use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MatterControllerState {
    Disabled,
    Starting,
    Ready,
    Commissioning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterNodeSummary {
    pub node_id: String,
    pub fabric_id: String,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterCommissioningStatus {
    pub enabled: bool,
    pub state: MatterControllerState,
    pub detail: String,
    pub commissioned_nodes: Vec<MatterNodeSummary>,
    pub production_attestation: bool,
    pub supports_ip: bool,
    pub supports_ble: bool,
    pub thread_credentials_configured: bool,
    pub wifi_credentials_configured: bool,
    pub live_subscriptions: usize,
    pub required_subscriptions: usize,
    pub recording_healthy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MatterCommissionTransport {
    Ip,
    BleThread,
    BleWifi,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterCommissionInput {
    pub setup_code: String,
    pub label: String,
    pub transport: MatterCommissionTransport,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct MatterCommissionableNode {
    pub id: String,
    pub name: String,
    pub discriminator: u16,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub device_type: Option<u32>,
    pub commissioning_mode: u8,
    pub addresses: Vec<String>,
    pub port: u16,
    pub discovered_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}
