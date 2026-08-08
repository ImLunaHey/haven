use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CapabilityValue {
    Number(f64),
    Boolean(bool),
    Text(String),
}

impl CapabilityValue {
    pub fn number(&self) -> Option<f64> {
        if let Self::Number(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    pub fn boolean(&self) -> Option<bool> {
        if let Self::Boolean(value) = self {
            Some(*value)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityKind {
    AbsoluteHumidity,
    ApparentPower,
    Aqi,
    Area,
    AtmosphericPressure,
    Temperature,
    TemperatureDelta,
    Humidity,
    Switch,
    Brightness,
    Occupancy,
    Motion,
    Illuminance,
    Battery,
    AirQuality,
    Power,
    Energy,
    Lock,
    Contact,
    Fan,
    Media,
    TargetTemperature,
    BloodGlucoseConcentration,
    CarbonDioxide,
    CarbonMonoxide,
    Conductivity,
    Current,
    DataRate,
    DataSize,
    Date,
    Distance,
    Duration,
    EnergyDistance,
    EnergyStorage,
    Enumeration,
    Frequency,
    Gas,
    Irradiance,
    Moisture,
    Monetary,
    NitrogenDioxide,
    NitrogenMonoxide,
    NitrousOxide,
    Ozone,
    Ph,
    Pm1,
    Pm25,
    Pm4,
    Pm10,
    PowerFactor,
    Precipitation,
    PrecipitationIntensity,
    Pressure,
    Radon,
    ReactiveEnergy,
    ReactivePower,
    SignalStrength,
    SoundPressure,
    Speed,
    SulphurDioxide,
    Timestamp,
    Uptime,
    VolatileOrganicCompounds,
    VolatileOrganicCompoundsParts,
    Voltage,
    Volume,
    VolumeFlowRate,
    VolumeStorage,
    Water,
    Weight,
    WindDirection,
    WindSpeed,
    Acceleration,
    Channel,
    Count,
    DewPoint,
    Gyroscope,
    Raw,
    Rotation,
    RotationalSpeed,
    SettingsRevision,
    Text,
    UvIndex,
    ButtonEvent,
    DimmerEvent,
    GenericBoolean,
    BatteryLow,
    BatteryCharging,
    Cold,
    Connectivity,
    Door,
    GarageDoor,
    GasDetected,
    Heat,
    LightDetected,
    MoistureDetected,
    Moving,
    Opening,
    Plug,
    PowerDetected,
    Presence,
    Problem,
    Running,
    Safety,
    Smoke,
    Sound,
    Tamper,
    UpdateAvailable,
    Vibration,
    Window,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStateClass {
    Measurement,
    MeasurementAngle,
    Total,
    TotalIncreasing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub id: Uuid,
    pub kind: CapabilityKind,
    pub name: String,
    pub writable: bool,
    pub unit: Option<String>,
    pub value: CapabilityValue,
    #[serde(default)]
    pub state_class: Option<CapabilityStateClass>,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceMetadata {
    #[serde(default)]
    pub protocol: Option<String>,
    #[serde(default)]
    pub integration: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub last_seen: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Uuid,
    pub room_id: Uuid,
    pub name: String,
    pub available: bool,
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub metadata: DeviceMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Home {
    pub id: Uuid,
    pub name: String,
    pub rooms: Vec<Room>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceEvent {
    pub event_id: Uuid,
    pub device_id: Uuid,
    pub capability_id: Uuid,
    pub value: CapabilityValue,
    pub timestamp: DateTime<Utc>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RealtimeEvent {
    StateChanged {
        event: DeviceEvent,
    },
    AutomationTriggered {
        automation_id: Uuid,
        name: String,
    },
    SceneActivated {
        scene_id: Uuid,
        name: String,
    },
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
        device: Device,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneAction {
    pub device_id: Uuid,
    pub capability_id: Uuid,
    pub value: CapabilityValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: Uuid,
    pub name: String,
    pub icon: String,
    pub actions: Vec<SceneAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Automation {
    pub id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub trigger: AutomationTrigger,
    #[serde(default)]
    pub conditions: Vec<AutomationCondition>,
    #[serde(default)]
    pub actions: Vec<AutomationAction>,
    #[serde(default = "default_automation_cooldown")]
    pub cooldown_seconds: u64,
    pub last_run: Option<DateTime<Utc>>,
}

fn default_automation_cooldown() -> u64 {
    300
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationTrigger {
    CapabilityChanged { capability_id: Uuid },
    NumericAbove { capability_id: Uuid, value: f64 },
    NumericBelow { capability_id: Uuid, value: f64 },
    BooleanBecameTrue { capability_id: Uuid },
    BooleanBecameFalse { capability_id: Uuid },
    Time { time: String, days: Vec<String> },
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOperator {
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationCondition {
    Comparison {
        capability_id: Uuid,
        operator: ComparisonOperator,
        value: CapabilityValue,
    },
    RoomOccupancy {
        room_id: Uuid,
        occupied: bool,
    },
    TimeRange {
        start: String,
        end: String,
    },
    HouseholdMode {
        mode: HouseholdMode,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationAction {
    SetCapability {
        device_id: Uuid,
        capability_id: Uuid,
        value: CapabilityValue,
    },
    ActivateScene {
        scene_id: Uuid,
    },
    CreateNotification {
        message: String,
    },
    Delay {
        seconds: u64,
    },
    LogEvent {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRun {
    pub id: Uuid,
    pub automation_id: Uuid,
    pub status: String,
    pub trigger: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub actions_executed: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub message: String,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub reason: String,
    pub outcome: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HouseholdMode {
    Home,
    Away,
    Night,
    Holiday,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseholdContext {
    pub mode: HouseholdMode,
    pub occupied_rooms: Vec<String>,
    pub evidence: String,
    pub next_action: String,
    pub since: DateTime<Utc>,
    pub manual_until: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_values_only_expose_matching_kind() {
        assert_eq!(CapabilityValue::Number(2.0).number(), Some(2.0));
        assert_eq!(CapabilityValue::Boolean(true).number(), None);
    }
}
