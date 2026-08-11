use super::{ActivityEntry, CameraEvent, CapabilityValue, Device, HouseholdContext};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceEvent {
    pub event_id: Uuid,
    pub device_id: Uuid,
    pub capability_id: Uuid,
    pub value: CapabilityValue,
    pub timestamp: DateTime<Utc>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RealtimeEvent {
    StateChanged {
        event: DeviceEvent,
    },
    AutomationTriggered {
        automation_id: Uuid,
        name: String,
    },
    AutomationRunChanged {
        automation_id: Uuid,
        run_id: Uuid,
        status: String,
    },
    SceneActivated {
        scene_id: Uuid,
        name: String,
    },
    ScenesChanged,
    AlertCreated {
        id: Uuid,
        message: String,
        timestamp: DateTime<Utc>,
    },
    ActivityCreated {
        entry: ActivityEntry,
    },
    ContextChanged {
        context: HouseholdContext,
    },
    DeviceAdded {
        device: Box<Device>,
    },
    DeviceRemoved {
        device_id: Uuid,
    },
    HomeStructureChanged,
    CalendarChanged,
    TodosChanged,
    DeviceAvailabilityChanged {
        device_id: Uuid,
        available: bool,
        timestamp: DateTime<Utc>,
    },
    NetworkChanged,
    CamerasChanged,
    CameraEventCreated {
        event: CameraEvent,
    },
    MediaChanged,
    WeatherChanged,
    SunChanged,
    ZigbeeChanged,
    MatterChanged,
    ThreadChanged,
    AppleTvChanged,
    NativeDiscoveryChanged,
    PlatformRestored {
        timestamp: DateTime<Utc>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_event_names_for_the_realtime_api_contract() {
        let value =
            serde_json::to_value(RealtimeEvent::NetworkChanged).expect("serialize realtime event");

        assert_eq!(value["type"], "network_changed");
    }
}
