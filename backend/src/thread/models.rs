use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ThreadControllerState {
    Disabled,
    Discovering,
    Connected,
    Empty,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ThreadBorderRouter {
    pub id: String,
    pub name: String,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub hostname: String,
    pub addresses: Vec<String>,
    pub port: u16,
    pub network_name: Option<String>,
    pub extended_pan_id: Option<String>,
    pub thread_version: Option<String>,
    pub protocol_version: Option<String>,
    pub border_agent_id: Option<String>,
    pub extended_address: Option<String>,
    pub domain_name: Option<String>,
    pub state_bitmap: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ThreadNetworkStatus {
    pub enabled: bool,
    pub state: ThreadControllerState,
    pub detail: String,
    pub routers: Vec<ThreadBorderRouter>,
    pub last_scan_at: Option<DateTime<Utc>>,
}

impl ThreadNetworkStatus {
    pub(super) fn disabled() -> Self {
        Self {
            enabled: false,
            state: ThreadControllerState::Disabled,
            detail: "Enable Thread discovery to find border routers on the local network.".into(),
            routers: Vec::new(),
            last_scan_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_status_never_invents_a_router() {
        let status = ThreadNetworkStatus::disabled();

        assert!(!status.enabled);
        assert_eq!(status.state, ThreadControllerState::Disabled);
        assert!(status.routers.is_empty());
    }
}
