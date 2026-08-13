use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DeviceControlPolicy {
    #[default]
    Controllable,
    MonitorOnly,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpdateDeviceControlPolicyInput {
    pub control_policy: DeviceControlPolicy,
}

impl DeviceControlPolicy {
    pub fn allows_automatic_control(self) -> bool {
        self == Self::Controllable
    }

    pub(crate) fn allows_command(self, protected_override: bool) -> bool {
        match self {
            Self::Controllable => true,
            Self::MonitorOnly => false,
            Self::Protected => protected_override,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DeviceMetadata;

    #[test]
    fn monitor_only_never_allows_commands() {
        assert!(!DeviceControlPolicy::MonitorOnly.allows_command(false));
        assert!(!DeviceControlPolicy::MonitorOnly.allows_command(true));
    }

    #[test]
    fn protected_requires_an_explicit_override() {
        assert!(!DeviceControlPolicy::Protected.allows_command(false));
        assert!(DeviceControlPolicy::Protected.allows_command(true));
        assert!(!DeviceControlPolicy::Protected.allows_automatic_control());
    }

    #[test]
    fn older_device_snapshots_default_to_controllable() {
        let metadata: DeviceMetadata = serde_json::from_value(serde_json::json!({
            "protocol": "matter"
        }))
        .expect("legacy metadata should deserialize");

        assert_eq!(metadata.control_policy(), DeviceControlPolicy::Controllable);
    }
}
