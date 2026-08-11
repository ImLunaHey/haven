use crate::config::SnmpTrackerConfig;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SnmpTrackerSettings {
    pub id: String,
    pub name: String,
    pub base_oid: String,
    pub mac: String,
}

pub(crate) fn snapshot(tracker: &SnmpTrackerConfig) -> SnmpTrackerSettings {
    SnmpTrackerSettings {
        id: tracker.id.clone(),
        name: tracker.name.clone(),
        base_oid: tracker.base_oid.clone(),
        mac: tracker.mac.clone(),
    }
}

pub(crate) fn config(tracker: SnmpTrackerSettings) -> SnmpTrackerConfig {
    SnmpTrackerConfig {
        id: tracker.id.trim().into(),
        name: tracker.name.trim().into(),
        base_oid: tracker.base_oid.trim().into(),
        mac: tracker.mac.trim().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_owner_entered_tracker_fields() {
        let tracker = config(SnmpTrackerSettings {
            id: " phone ".into(),
            name: " Luna phone ".into(),
            base_oid: " 1.3.6.1.2.1.4.22.1.2 ".into(),
            mac: " 00:11:22:aa:bb:cc ".into(),
        });
        assert_eq!(tracker.id, "phone");
        assert_eq!(tracker.name, "Luna phone");
        assert_eq!(tracker.base_oid, "1.3.6.1.2.1.4.22.1.2");
        assert_eq!(tracker.mac, "00:11:22:aa:bb:cc");
    }
}
