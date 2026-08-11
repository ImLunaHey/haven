use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Owner,
    Member,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AuthenticatedUser {
    pub username: String,
    pub name: String,
    pub role: UserRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AuthStatus {
    pub enabled: bool,
    pub authenticated: bool,
    pub user: Option<AuthenticatedUser>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(untagged)]
pub enum CapabilityValue {
    Number(f64),
    Boolean(bool),
    Text(String),
    TextList(Vec<String>),
    LightColors(Vec<LightColor>),
    LightMatrix(LightMatrix),
    LightingEffect(LightingEffect),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightColor {
    pub hue: f64,
    pub saturation: f64,
    pub brightness: f64,
    pub kelvin: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightMatrix {
    pub tiles: Vec<LightMatrixTile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightMatrixTile {
    pub index: u8,
    pub width: u8,
    pub height: u8,
    pub x: f64,
    pub y: f64,
    pub colors: Vec<LightColor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LightingEffectMode {
    Off,
    Move,
    Morph,
    Flame,
    SkySunrise,
    SkySunset,
    SkyClouds,
}

impl LightingEffectMode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Move => "move",
            Self::Morph => "morph",
            Self::Flame => "flame",
            Self::SkySunrise => "sky_sunrise",
            Self::SkySunset => "sky_sunset",
            Self::SkyClouds => "sky_clouds",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LightingEffectDirection {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightingEffect {
    pub mode: LightingEffectMode,
    pub speed_ms: u32,
    /// The requested run time when commanding an effect, and the time left when observed.
    /// Zero means that the effect should continue until explicitly stopped.
    pub remaining_seconds: u64,
    pub direction: Option<LightingEffectDirection>,
    pub palette: Vec<LightColor>,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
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
    SwitchChannel,
    Brightness,
    Occupancy,
    Motion,
    Illuminance,
    InfraredBrightness,
    LightZones,
    LightMatrix,
    LightingEffect,
    SanitisingCycle,
    SanitisingDuration,
    SanitisingIndicator,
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
    CpuUsage,
    MemoryUsage,
    DiskUsage,
    LoadAverage,
    LoadPercentage,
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
    ColorTemperature,
    ColorHue,
    ColorSaturation,
    ColorX,
    ColorY,
    Effect,
    FanPercentage,
    FanPresetMode,
    FanOscillating,
    FanDirection,
    CoverPosition,
    CoverTilt,
    CoverState,
    ValvePosition,
    HvacMode,
    HvacAction,
    ClimatePreset,
    TargetHumidity,
    MediaState,
    MediaVolume,
    MediaMuted,
    MediaSource,
    MediaPosition,
    AlarmState,
    Siren,
    SirenTone,
    SirenDuration,
    CameraStream,
    Snapshot,
    HumidifierMode,
    WaterHeaterMode,
    TargetTemperatureHigh,
    TargetTemperatureLow,
    VacuumState,
    VacuumCommand,
    VacuumFanSpeed,
    VacuumAreas,
    LawnMowerState,
    LawnMowerCommand,
    Latitude,
    Longitude,
    Location,
    WeatherCondition,
    SunState,
    SolarElevation,
    SolarAzimuth,
    SunRising,
    NextDawn,
    NextDusk,
    NextSunrise,
    NextSunset,
    NextSolarNoon,
    NextSolarMidnight,
    UpdateVersion,
    UpdateProgress,
    UpdateInstalling,
    RemoteCommand,
    Wake,
    UpsCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStateClass {
    Measurement,
    MeasurementAngle,
    Total,
    TotalIncreasing,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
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
    #[serde(default)]
    #[ts(optional = nullable)]
    pub constraints: Option<CapabilityConstraints>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct CapabilityConstraints {
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub step: Option<f64>,
    pub minimum_length: Option<usize>,
    pub maximum_length: Option<usize>,
    pub pattern: Option<String>,
    pub password: bool,
    pub has_date: bool,
    pub has_time: bool,
}

impl Capability {
    pub fn accepts(&self, value: &CapabilityValue) -> bool {
        let same_type = matches!(
            (&self.value, value),
            (CapabilityValue::Number(_), CapabilityValue::Number(_))
                | (CapabilityValue::Boolean(_), CapabilityValue::Boolean(_))
                | (CapabilityValue::Text(_), CapabilityValue::Text(_))
                | (CapabilityValue::TextList(_), CapabilityValue::TextList(_))
                | (
                    CapabilityValue::LightColors(_),
                    CapabilityValue::LightColors(_)
                )
                | (
                    CapabilityValue::LightMatrix(_),
                    CapabilityValue::LightMatrix(_)
                )
                | (
                    CapabilityValue::LightingEffect(_),
                    CapabilityValue::LightingEffect(_)
                )
        );
        if !same_type {
            return false;
        }
        match value {
            CapabilityValue::Number(number) if !number.is_finite() => false,
            CapabilityValue::Number(number)
                if matches!(
                    self.kind,
                    CapabilityKind::Brightness
                        | CapabilityKind::InfraredBrightness
                        | CapabilityKind::Battery
                        | CapabilityKind::Humidity
                        | CapabilityKind::CoverPosition
                        | CapabilityKind::CoverTilt
                        | CapabilityKind::ValvePosition
                        | CapabilityKind::FanPercentage
                        | CapabilityKind::TargetHumidity
                        | CapabilityKind::ColorSaturation
                        | CapabilityKind::MediaVolume
                        | CapabilityKind::UpdateProgress
                ) =>
            {
                (0.0..=100.0).contains(number)
            }
            CapabilityValue::Number(number) if self.kind == CapabilityKind::ColorTemperature => {
                (153.0..=500.0).contains(number)
            }
            CapabilityValue::Number(number) if self.kind == CapabilityKind::ColorHue => {
                (0.0..=360.0).contains(number)
            }
            CapabilityValue::Number(number)
                if matches!(self.kind, CapabilityKind::ColorX | CapabilityKind::ColorY) =>
            {
                (0.0..=1.0).contains(number)
            }
            CapabilityValue::Text(value) if !self.options.is_empty() => {
                self.options.iter().any(|option| option == value)
            }
            CapabilityValue::Number(number) if self.constraints.is_some() => {
                let constraints = self.constraints.as_ref().expect("checked above");
                constraints.minimum.is_none_or(|minimum| *number >= minimum)
                    && constraints.maximum.is_none_or(|maximum| *number <= maximum)
                    && constraints.step.is_none_or(|step| {
                        let origin = constraints.minimum.unwrap_or(0.0);
                        ((*number - origin) / step - ((*number - origin) / step).round()).abs()
                            < 1e-7
                    })
            }
            CapabilityValue::Text(value) if self.constraints.is_some() => {
                let constraints = self.constraints.as_ref().expect("checked above");
                constraints
                    .minimum_length
                    .is_none_or(|minimum| value.chars().count() >= minimum)
                    && constraints
                        .maximum_length
                        .is_none_or(|maximum| value.chars().count() <= maximum)
                    && constraints.pattern.as_ref().is_none_or(|pattern| {
                        regex::Regex::new(pattern).is_ok_and(|regex| regex.is_match(value))
                    })
                    && valid_datetime_helper(value, constraints)
            }
            CapabilityValue::TextList(values) => {
                !values.is_empty()
                    && values.len() <= 32
                    && values.iter().all(|value| {
                        value.len() <= 128
                            && (self.options.is_empty() || self.options.contains(value))
                    })
                    && values
                        .iter()
                        .enumerate()
                        .all(|(index, value)| !values[..index].contains(value))
            }
            CapabilityValue::LightColors(colors) => {
                !colors.is_empty()
                    && colors.len() <= u16::MAX as usize
                    && colors.iter().all(|color| {
                        color.hue.is_finite()
                            && (0.0..=360.0).contains(&color.hue)
                            && color.saturation.is_finite()
                            && (0.0..=100.0).contains(&color.saturation)
                            && color.brightness.is_finite()
                            && (0.0..=100.0).contains(&color.brightness)
                            && (1_500..=9_000).contains(&color.kelvin)
                    })
            }
            CapabilityValue::LightMatrix(matrix) => valid_light_matrix(matrix),
            CapabilityValue::LightingEffect(effect) => {
                valid_lighting_effect(effect)
                    && (self.options.is_empty()
                        || self
                            .options
                            .iter()
                            .any(|option| option == effect.mode.as_str()))
            }
            _ => true,
        }
    }
}

fn valid_light_color(color: &LightColor) -> bool {
    color.hue.is_finite()
        && (0.0..=360.0).contains(&color.hue)
        && color.saturation.is_finite()
        && (0.0..=100.0).contains(&color.saturation)
        && color.brightness.is_finite()
        && (0.0..=100.0).contains(&color.brightness)
        && (1_500..=9_000).contains(&color.kelvin)
}

pub(crate) fn valid_lighting_effect(effect: &LightingEffect) -> bool {
    (100..=3_600_000).contains(&effect.speed_ms)
        && effect.remaining_seconds <= 31_536_000
        && effect.palette.len() <= 16
        && effect.palette.iter().all(valid_light_color)
        && match effect.mode {
            LightingEffectMode::Off => true,
            LightingEffectMode::Move => effect.direction.is_some() && effect.palette.is_empty(),
            LightingEffectMode::Morph => !effect.palette.is_empty(),
            LightingEffectMode::Flame => effect.palette.is_empty(),
            LightingEffectMode::SkySunrise
            | LightingEffectMode::SkySunset
            | LightingEffectMode::SkyClouds => effect.palette.len() >= 6,
        }
}

pub(crate) fn valid_light_matrix(matrix: &LightMatrix) -> bool {
    !matrix.tiles.is_empty()
        && matrix.tiles.len() <= 16
        && matrix.tiles.iter().enumerate().all(|(position, tile)| {
            tile.index as usize == position
                && (1..=8).contains(&tile.width)
                && (1..=8).contains(&tile.height)
                && tile.x.is_finite()
                && tile.y.is_finite()
                && tile.colors.len() == usize::from(tile.width) * usize::from(tile.height)
                && tile.colors.iter().all(|color| {
                    color.hue.is_finite()
                        && (0.0..=360.0).contains(&color.hue)
                        && color.saturation.is_finite()
                        && (0.0..=100.0).contains(&color.saturation)
                        && color.brightness.is_finite()
                        && (0.0..=100.0).contains(&color.brightness)
                        && (1_500..=9_000).contains(&color.kelvin)
                })
        })
}

pub(crate) fn valid_datetime_helper(value: &str, constraints: &CapabilityConstraints) -> bool {
    match (constraints.has_date, constraints.has_time) {
        (true, true) => chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M").is_ok(),
        (true, false) => chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok(),
        (false, true) => chrono::NaiveTime::parse_from_str(value, "%H:%M").is_ok(),
        (false, false) => true,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
#[ts(export)]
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
    #[serde(default)]
    pub energy_role: Option<EnergyRole>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub helper: Option<HelperDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct HelperDefinition {
    pub kind: HelperKind,
    pub source_capability_ids: Vec<Uuid>,
    pub mode: Option<String>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub window: usize,
    pub coefficients: Vec<f64>,
    pub options: Vec<String>,
    pub timezone: Option<String>,
    pub output_capability_id: Option<Uuid>,
    pub actuator_capability_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum HelperKind {
    Threshold,
    MinMax,
    Derivative,
    Integral,
    Statistics,
    Filter,
    Trend,
    Group,
    MoldIndicator,
    Compensation,
    Bayesian,
    Proximity,
    UtilityMeter,
    HistoryStats,
    Template,
    TimesOfDay,
    Workday,
    Holiday,
    Random,
    GenericThermostat,
    GenericHygrostat,
    Timer,
    Alert,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyRole {
    Grid,
    Solar,
    Battery,
    Load,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Device {
    pub id: Uuid,
    pub room_id: Uuid,
    pub name: String,
    pub available: bool,
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub metadata: DeviceMetadata,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum VirtualDeviceTemplate {
    Light,
    LightStrip,
    MatrixLight,
    ClimateSensor,
    PresenceSensor,
    SmartPlug,
    Fan,
    Lock,
    ContactSensor,
    Camera,
    RobotVacuum,
    RobotMower,
    EnergyMeter,
    InputBoolean,
    InputNumber,
    InputDatetime,
    InputSelect,
    InputText,
    InputButton,
    Counter,
    Threshold,
    MinMax,
    Derivative,
    Integral,
    Statistics,
    Filter,
    Trend,
    Group,
    MoldIndicator,
    Compensation,
    Bayesian,
    Proximity,
    UtilityMeter,
    HistoryStats,
    Template,
    TimesOfDay,
    Workday,
    Holiday,
    Random,
    GenericThermostat,
    GenericHygrostat,
    Timer,
    Alert,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct VirtualDeviceTemplateInfo {
    pub id: VirtualDeviceTemplate,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateVirtualDeviceInput {
    pub template: VirtualDeviceTemplate,
    pub room_id: Uuid,
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub helper: Option<HelperOptions>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export, optional_fields)]
pub struct HelperOptions {
    pub initial_boolean: Option<bool>,
    pub initial_number: Option<f64>,
    pub initial_text: Option<String>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub step: Option<f64>,
    pub unit: Option<String>,
    pub options: Option<Vec<String>>,
    pub minimum_length: Option<usize>,
    pub maximum_length: Option<usize>,
    pub pattern: Option<String>,
    pub password: Option<bool>,
    pub has_date: Option<bool>,
    pub has_time: Option<bool>,
    pub source_capability_ids: Option<Vec<Uuid>>,
    pub mode: Option<String>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub window: Option<usize>,
    pub coefficients: Option<Vec<f64>>,
    pub timezone: Option<String>,
    pub actuator_capability_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DeviceDiagnosticSeverity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DeviceDiagnostic {
    pub code: String,
    pub severity: DeviceDiagnosticSeverity,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CertificationCheckStatus {
    Passed,
    NeedsEvidence,
    Blocked,
    NotApplicable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DeviceCertificationState {
    Certified,
    NeedsEvidence,
    Blocked,
    TestOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct DeviceCertificationCheck {
    pub id: String,
    pub label: String,
    pub status: CertificationCheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct DeviceCertification {
    pub id: Uuid,
    pub device_id: Uuid,
    pub device_name: String,
    pub room_name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub protocol: Option<String>,
    pub firmware: Option<String>,
    pub state: DeviceCertificationState,
    pub checks: Vec<DeviceCertificationCheck>,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceTimelineEvent {
    pub id: Uuid,
    pub device_id: Uuid,
    pub event_type: String,
    pub capability_id: Option<Uuid>,
    pub capability_name: Option<String>,
    pub value: Option<CapabilityValue>,
    pub source: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceDetail {
    pub device: Device,
    pub room_name: String,
    pub diagnostics: Vec<DeviceDiagnostic>,
    pub events: Vec<DeviceTimelineEvent>,
    pub automation_ids: Vec<Uuid>,
    pub scene_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AutomationSuggestion {
    pub key: String,
    pub title: String,
    pub description: String,
    pub automation_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AutomationPackState {
    Ready,
    Installed,
    MissingRequirements,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AutomationPack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub state: AutomationPackState,
    pub automation_count: usize,
    pub missing_requirements: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Room {
    pub id: Uuid,
    #[serde(default)]
    pub area_id: Option<Uuid>,
    pub name: String,
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Area {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Home {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub areas: Vec<Area>,
    pub rooms: Vec<Room>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergySource {
    pub device_id: Uuid,
    pub capability_id: Uuid,
    pub name: String,
    pub role: EnergyRole,
    pub power_w: f64,
    pub energy_today_kwh: Option<f64>,
    pub charge_percent: Option<f64>,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyBreakdown {
    pub id: Uuid,
    pub name: String,
    pub power_w: f64,
    pub energy_today_kwh: Option<f64>,
    pub share_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyOverview {
    pub generated_at: DateTime<Utc>,
    pub home_consumption_w: f64,
    pub solar_generation_w: f64,
    pub grid_import_w: f64,
    pub grid_export_w: f64,
    pub battery_power_w: f64,
    pub battery_charge_percent: Option<f64>,
    pub energy_today_kwh: f64,
    pub self_sufficiency_percent: Option<f64>,
    pub sources: Vec<EnergySource>,
    pub devices: Vec<EnergyBreakdown>,
    pub rooms: Vec<EnergyBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkPort {
    pub index: u16,
    pub name: String,
    pub up: bool,
    pub speed_mbps: Option<u32>,
    pub poe_power_w: Option<f64>,
    pub poe_enabled: bool,
    pub client_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkInfrastructure {
    pub id: String,
    pub name: String,
    pub model: String,
    pub kind: String,
    pub ip_address: Option<String>,
    pub online: bool,
    pub firmware: Option<String>,
    pub uptime_seconds: Option<u64>,
    pub client_count: u32,
    pub poe_power_w: f64,
    pub download_bps: f64,
    pub upload_bps: f64,
    pub ports: Vec<NetworkPort>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkClient {
    pub id: String,
    pub name: String,
    pub vendor: Option<String>,
    pub ip_address: Option<String>,
    pub connection: String,
    pub network: Option<String>,
    pub connected_to: Option<String>,
    pub connected_to_id: Option<String>,
    pub signal_dbm: Option<i16>,
    pub uptime_seconds: Option<u64>,
    pub download_bps: f64,
    pub upload_bps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkOverview {
    pub generated_at: DateTime<Utc>,
    pub status: String,
    pub devices: Vec<NetworkInfrastructure>,
    pub clients: Vec<NetworkClient>,
    pub total_poe_power_w: f64,
    pub download_bps: f64,
    pub upload_bps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct CameraChannel {
    pub id: u8,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct CameraDevice {
    pub id: String,
    pub name: String,
    pub model: String,
    pub integration: String,
    pub live_stream_url: Option<String>,
    pub online: bool,
    pub recording: bool,
    pub recording_mode: CameraRecordingMode,
    pub motion_detection: bool,
    pub firmware: Option<String>,
    pub ip_address: Option<String>,
    pub network_client_id: Option<String>,
    pub connected_to: Option<String>,
    pub connected_to_id: Option<String>,
    pub poe_power_w: Option<f64>,
    pub has_smart_detect: bool,
    pub has_package_camera: bool,
    pub has_speaker: bool,
    pub microphone_enabled: bool,
    pub last_seen: Option<DateTime<Utc>>,
    pub channels: Vec<CameraChannel>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CameraRecordingMode {
    Never,
    Detections,
    Always,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CameraRecordingInput {
    pub mode: CameraRecordingMode,
    pub motion_detection: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ProtectManagementAccess {
    Unknown,
    Allowed,
    Denied,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ProtectDiagnostics {
    pub enabled: bool,
    pub status: String,
    pub camera_count: usize,
    pub online_camera_count: usize,
    pub live_view_available: bool,
    pub event_timeline_available: bool,
    pub management_access: ProtectManagementAccess,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CameraEventKind {
    Motion,
    SmartDetection,
    Doorbell,
    CameraConnected,
    CameraDisconnected,
    CameraUpdate,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CameraDetectionKind {
    Person,
    Vehicle,
    Animal,
    Package,
    SmokeAlarm,
    CarbonMonoxideAlarm,
    BabyCry,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct CameraEvent {
    pub id: String,
    pub camera_id: Option<String>,
    pub camera_name: Option<String>,
    pub kind: CameraEventKind,
    pub detections: Vec<CameraDetectionKind>,
    pub score: Option<f64>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub has_thumbnail: bool,
    pub has_clip: bool,
    pub source_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MediaPlaybackState {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct MediaSession {
    pub id: String,
    pub user_name: Option<String>,
    pub device_name: String,
    pub client: String,
    pub state: MediaPlaybackState,
    pub item_id: Option<String>,
    pub title: Option<String>,
    pub series_name: Option<String>,
    pub season_name: Option<String>,
    pub media_type: Option<String>,
    pub position_seconds: Option<u64>,
    pub duration_seconds: Option<u64>,
    pub last_activity: Option<DateTime<Utc>>,
    pub supports_remote_control: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct MediaOverview {
    pub status: String,
    pub server_name: Option<String>,
    pub version: Option<String>,
    pub sessions: Vec<MediaSession>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct MediaItem {
    pub id: String,
    pub name: String,
    pub media_type: String,
    pub series_name: Option<String>,
    pub season_name: Option<String>,
    pub production_year: Option<i64>,
    pub duration_seconds: Option<u64>,
    pub community_rating: Option<f64>,
    pub has_image: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MediaCommand {
    PlayPause,
    Pause,
    Resume,
    Stop,
    Next,
    Previous,
    Seek { position_seconds: u64 },
    PlayItem { item_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MediaControlAction {
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MediaAutomationPresetInput {
    pub scene_id: Uuid,
    pub attention_scene_id: Option<Uuid>,
    pub device_name: Option<String>,
    pub camera_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MediaAutomationReadiness {
    pub location_configured: bool,
    pub scenes_available: bool,
    pub players_available: bool,
    pub cameras_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IntegrationControllerStatus {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ZWaveControllerState {
    Disabled,
    Starting,
    Ready,
    Including,
    Excluding,
    Healing,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZWaveNodeSummary {
    pub node_id: u16,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware_version: Option<String>,
    pub ready: bool,
    pub secure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZWaveControllerStatus {
    pub enabled: bool,
    pub state: ZWaveControllerState,
    pub serial_port: String,
    pub driver_version: Option<String>,
    pub home_id: Option<String>,
    pub controller_node_id: Option<u16>,
    pub nodes: Vec<ZWaveNodeSummary>,
    pub backup_available: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum ZWaveOperationInput {
    StartInclusion { pin: Option<String> },
    StartExclusion,
    Stop,
    ProvisionSmartstart { qr_code: String },
    UnprovisionSmartstart { dsk_or_node_id: String },
    Heal,
    Ping { node_id: u16 },
    RefreshNode { node_id: u16 },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZWaveBackupStatus {
    pub available: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZWaveNetworkBackup {
    pub format: String,
    pub created_at: DateTime<Utc>,
    pub driver_version: Option<String>,
    pub data_base64: String,
    pub checksum: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RestoreZWaveNetworkInput {
    pub confirmation: String,
    pub backup: ZWaveNetworkBackup,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum HomeKitControllerState {
    Disabled,
    Starting,
    Ready,
    Discovering,
    Pairing,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HomeKitAccessorySummary {
    pub id: String,
    pub name: String,
    pub paired: bool,
    pub category: u16,
    pub transport: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HomeKitControllerStatus {
    pub enabled: bool,
    pub state: HomeKitControllerState,
    pub paired_accessories: Vec<String>,
    pub discovered: Vec<HomeKitAccessorySummary>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct HomeKitPairInput {
    pub accessory_id: String,
    pub setup_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ZigbeeControllerState {
    Disabled,
    Connecting,
    Ready,
    Commissioning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct ZigbeeCommissioningStatus {
    pub enabled: bool,
    pub state: ZigbeeControllerState,
    pub transport: String,
    pub channel: u8,
    pub session_id: Option<Uuid>,
    pub permit_join_until: Option<DateTime<Utc>>,
    pub discovered_devices: usize,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct StartZigbeeCommissioningInput {
    pub duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct CreateZigbeeNetworkInput {
    pub confirmation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZigbeeNetworkBackup {
    pub format: String,
    pub version: u16,
    pub created_at: DateTime<Utc>,
    pub channel: u8,
    pub extended_pan_id: String,
    pub pan_id: u16,
    pub trust_center_eui64: String,
    pub network_key: String,
    pub checksum: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZigbeeBackupStatus {
    pub available: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub network_fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RestoreZigbeeNetworkInput {
    pub confirmation: String,
    pub backup: ZigbeeNetworkBackup,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ZigbeeOtaState {
    Idle,
    Offered,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct ZigbeeOtaStatus {
    pub state: ZigbeeOtaState,
    pub description: Option<String>,
    pub manufacturer_code: Option<u16>,
    pub image_type: Option<u16>,
    pub file_version: Option<u32>,
    pub bytes_total: Option<u64>,
    pub progress_percent: Option<f64>,
    pub detail: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ZigbeeDiagnostics {
    pub controller_state: ZigbeeControllerState,
    pub connected_since: Option<DateTime<Utc>>,
    pub reconnect_attempts: u64,
    pub reports_received: u64,
    pub last_report_at: Option<DateTime<Utc>>,
    pub commands_succeeded: u64,
    pub commands_failed: u64,
    pub last_error: Option<String>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalendarEvent {
    pub id: Uuid,
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub all_day: bool,
    pub location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TodoItem {
    pub id: Uuid,
    pub title: String,
    pub completed: bool,
    pub due: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConversationResponse {
    pub speech: String,
    pub action: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeatherForecastPoint {
    pub timestamp: DateTime<Utc>,
    pub condition: String,
    pub temperature: f64,
    pub temperature_low: f64,
    pub precipitation_probability: f64,
    pub wind_speed: f64,
    pub wind_bearing: f64,
    pub humidity: Option<f64>,
    pub pressure: Option<f64>,
    pub cloud_coverage: Option<f64>,
    pub precipitation: Option<f64>,
    pub dew_point: Option<f64>,
    pub uv_index: Option<f64>,
    pub visibility: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeatherForecast {
    pub generated_at: DateTime<Utc>,
    pub unit: String,
    pub points: Vec<WeatherForecastPoint>,
}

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
    NativeDiscoveryChanged,
    PlatformRestored {
        timestamp: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SceneAction {
    pub device_id: Uuid,
    pub capability_id: Uuid,
    pub value: CapabilityValue,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Scene {
    pub id: Uuid,
    pub name: String,
    pub icon: String,
    pub actions: Vec<SceneAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SceneInput {
    pub name: String,
    pub icon: String,
    pub actions: Vec<SceneAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Automation {
    pub id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub trigger: AutomationTrigger,
    #[serde(default)]
    pub conditions: Vec<AutomationCondition>,
    #[serde(default)]
    pub actions: Vec<AutomationAction>,
    pub cooldown_seconds: u64,
    pub policy: AutomationPolicy,
    pub last_run: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AutomationExecutionMode {
    Single,
    Restart,
    Queued,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct AutomationPolicy {
    pub for_seconds: u64,
    pub hysteresis: f64,
    pub execution_mode: AutomationExecutionMode,
    pub max_runtime_seconds: u64,
    pub retry_attempts: u8,
    pub retry_delay_seconds: u64,
}

impl Default for AutomationPolicy {
    fn default() -> Self {
        Self {
            for_seconds: 0,
            hysteresis: 0.0,
            execution_mode: AutomationExecutionMode::Single,
            max_runtime_seconds: 300,
            retry_attempts: 0,
            retry_delay_seconds: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationTrigger {
    CapabilityChanged {
        capability_id: Uuid,
    },
    NumericAbove {
        capability_id: Uuid,
        value: f64,
    },
    NumericBelow {
        capability_id: Uuid,
        value: f64,
    },
    BooleanBecameTrue {
        capability_id: Uuid,
    },
    BooleanBecameFalse {
        capability_id: Uuid,
    },
    EventReceived {
        capability_id: Uuid,
        value: Option<String>,
    },
    Time {
        time: String,
        days: Vec<String>,
    },
    HouseholdModeChanged {
        mode: HouseholdMode,
    },
    CameraEvent {
        camera_id: Option<String>,
        kind: Option<CameraEventKind>,
        detection: Option<CameraDetectionKind>,
    },
    MediaPlayback {
        device_name: Option<String>,
        state: MediaPlaybackState,
    },
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOperator {
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationCondition {
    Comparison {
        capability_id: Uuid,
        operator: ComparisonOperator,
        value: CapabilityValue,
    },
    CapabilityComparison {
        left_capability_id: Uuid,
        operator: ComparisonOperator,
        right_capability_id: Uuid,
        margin: f64,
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
    SunBelowHorizon {
        offset_minutes: i32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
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
    ActivateSceneWithRestore {
        scene_id: Uuid,
        restore_key: String,
    },
    RestoreScene {
        restore_key: String,
    },
    ControlMedia {
        device_name: Option<String>,
        command: MediaControlAction,
    },
    SpeakAnnouncement {
        device_id: Uuid,
        message: String,
        language: Option<String>,
        #[serde(default)]
        slow: bool,
    },
    CreateNotification {
        message: String,
    },
    Delay {
        seconds: u64,
    },
    WaitUntil {
        condition: AutomationCondition,
        timeout_seconds: u64,
    },
    Choose {
        condition: AutomationCondition,
        then_actions: Vec<AutomationAction>,
        else_actions: Vec<AutomationAction>,
    },
    LogEvent {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Notification {
    pub id: Uuid,
    pub message: String,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct NotificationDeliverySettings {
    pub config_writable: bool,
    pub enabled: bool,
    pub webhook_configured: bool,
    pub title: String,
    pub sound: String,
    pub interruption_level: String,
    pub quiet_hours_interruption_level: String,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct UpdateNotificationDeliveryInput {
    pub enabled: bool,
    pub webhook_key: Option<String>,
    pub clear_webhook: bool,
    pub title: String,
    pub sound: String,
    pub interruption_level: String,
    pub quiet_hours_interruption_level: String,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActivityEntry {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub reason: String,
    pub outcome: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum HouseholdMode {
    Home,
    Away,
    Night,
    Holiday,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PersonPresenceState {
    Home,
    Away,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct PersonPresence {
    pub id: String,
    pub name: String,
    pub state: PersonPresenceState,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct HouseholdContext {
    pub mode: HouseholdMode,
    pub occupied_rooms: Vec<String>,
    #[serde(default)]
    pub people: Vec<PersonPresence>,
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

    #[test]
    fn automation_policy_is_required_in_serialized_rules() {
        let document = serde_json::json!({
            "id": Uuid::new_v4(),
            "name": "New rule",
            "enabled": true,
            "trigger": { "type": "manual" },
            "conditions": [],
            "actions": [{ "type": "log_event", "message": "done" }],
            "cooldown_seconds": 0,
            "last_run": null
        });

        assert!(serde_json::from_value::<Automation>(document).is_err());
    }

    #[test]
    fn automation_cooldown_is_required_in_serialized_rules() {
        let document = serde_json::json!({
            "id": Uuid::new_v4(),
            "name": "New rule",
            "enabled": true,
            "trigger": { "type": "manual" },
            "conditions": [],
            "actions": [{ "type": "log_event", "message": "done" }],
            "policy": {
                "for_seconds": 0,
                "hysteresis": 0.0,
                "execution_mode": "single",
                "max_runtime_seconds": 300,
                "retry_attempts": 0,
                "retry_delay_seconds": 5
            },
            "last_run": null
        });

        assert!(serde_json::from_value::<Automation>(document).is_err());
    }

    #[test]
    fn capability_constraints_reject_wrong_types_and_ranges() {
        let capability = Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::CoverPosition,
            name: "Position".into(),
            writable: true,
            unit: Some("%".into()),
            value: CapabilityValue::Number(50.0),
            state_class: None,
            options: vec![],
            constraints: None,
        };
        assert!(capability.accepts(&CapabilityValue::Number(100.0)));
        assert!(!capability.accepts(&CapabilityValue::Number(101.0)));
        assert!(!capability.accepts(&CapabilityValue::Boolean(true)));

        let color_temperature = Capability {
            kind: CapabilityKind::ColorTemperature,
            name: "White temperature".into(),
            unit: Some("mired".into()),
            value: CapabilityValue::Number(250.0),
            ..capability.clone()
        };
        assert!(color_temperature.accepts(&CapabilityValue::Number(153.0)));
        assert!(color_temperature.accepts(&CapabilityValue::Number(500.0)));
        assert!(!color_temperature.accepts(&CapabilityValue::Number(501.0)));

        let constrained_number = Capability {
            kind: CapabilityKind::Count,
            name: "Level".into(),
            unit: None,
            value: CapabilityValue::Number(2.5),
            constraints: Some(CapabilityConstraints {
                minimum: Some(0.0),
                maximum: Some(10.0),
                step: Some(0.5),
                ..CapabilityConstraints::default()
            }),
            ..capability.clone()
        };
        assert!(constrained_number.accepts(&CapabilityValue::Number(7.5)));
        assert!(!constrained_number.accepts(&CapabilityValue::Number(7.2)));
        assert!(!constrained_number.accepts(&CapabilityValue::Number(-0.5)));

        let constrained_text = Capability {
            kind: CapabilityKind::Text,
            name: "Code".into(),
            unit: None,
            value: CapabilityValue::Text("AB12".into()),
            constraints: Some(CapabilityConstraints {
                minimum_length: Some(4),
                maximum_length: Some(6),
                pattern: Some("^[A-Z]{2}[0-9]{2,4}$".into()),
                ..CapabilityConstraints::default()
            }),
            ..capability
        };
        assert!(constrained_text.accepts(&CapabilityValue::Text("XY123".into())));
        assert!(!constrained_text.accepts(&CapabilityValue::Text("xy123".into())));
        assert!(!constrained_text.accepts(&CapabilityValue::Text("AB1".into())));
    }

    #[test]
    fn cleaner_area_capability_accepts_only_unique_known_areas() {
        let capability = Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::VacuumAreas,
            name: "Clean areas".into(),
            writable: true,
            unit: None,
            value: CapabilityValue::TextList(vec!["Lounge".into()]),
            state_class: None,
            options: vec!["Lounge".into(), "Kitchen".into(), "Bedroom".into()],
            constraints: None,
        };

        assert!(capability.accepts(&CapabilityValue::TextList(vec![
            "Lounge".into(),
            "Kitchen".into(),
        ])));
        assert!(!capability.accepts(&CapabilityValue::TextList(vec![])));
        assert!(!capability.accepts(&CapabilityValue::TextList(vec!["Garage".into(),])));
        assert!(!capability.accepts(&CapabilityValue::TextList(vec![
            "Lounge".into(),
            "Lounge".into(),
        ])));
    }

    #[test]
    fn light_zone_capability_rejects_invalid_typed_colors() {
        let color = LightColor {
            hue: 220.0,
            saturation: 70.0,
            brightness: 50.0,
            kelvin: 3_500,
        };
        let capability = Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::LightZones,
            name: "Light zones".into(),
            writable: true,
            unit: None,
            value: CapabilityValue::LightColors(vec![color.clone()]),
            state_class: None,
            options: Vec::new(),
            constraints: None,
        };
        assert!(capability.accepts(&CapabilityValue::LightColors(vec![color.clone()])));
        assert!(!capability.accepts(&CapabilityValue::LightColors(Vec::new())));
        assert!(
            !capability.accepts(&CapabilityValue::LightColors(vec![LightColor {
                hue: f64::NAN,
                ..color
            }]))
        );
    }

    #[test]
    fn light_matrix_requires_complete_bounded_tile_geometry() {
        let color = LightColor {
            hue: 30.0,
            saturation: 80.0,
            brightness: 60.0,
            kelvin: 3_500,
        };
        let matrix = LightMatrix {
            tiles: vec![LightMatrixTile {
                index: 0,
                width: 2,
                height: 2,
                x: 0.0,
                y: 0.0,
                colors: vec![color; 4],
            }],
        };
        let capability = Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::LightMatrix,
            name: "Light matrix".into(),
            writable: true,
            unit: None,
            value: CapabilityValue::LightMatrix(matrix.clone()),
            state_class: None,
            options: Vec::new(),
            constraints: None,
        };
        assert!(capability.accepts(&CapabilityValue::LightMatrix(matrix.clone())));
        let mut incomplete = matrix;
        incomplete.tiles[0].colors.pop();
        assert!(!capability.accepts(&CapabilityValue::LightMatrix(incomplete)));
    }

    #[test]
    fn lighting_effects_require_mode_specific_typed_fields() {
        let capability = Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::LightingEffect,
            name: "Firmware effect".into(),
            writable: true,
            unit: None,
            value: CapabilityValue::LightingEffect(LightingEffect {
                mode: LightingEffectMode::Off,
                speed_ms: 3_000,
                remaining_seconds: 0,
                direction: None,
                palette: Vec::new(),
            }),
            state_class: None,
            options: vec!["off".into(), "move".into()],
            constraints: None,
        };
        assert!(
            capability.accepts(&CapabilityValue::LightingEffect(LightingEffect {
                mode: LightingEffectMode::Move,
                speed_ms: 2_000,
                remaining_seconds: 0,
                direction: Some(LightingEffectDirection::Forward),
                palette: Vec::new(),
            }))
        );
        assert!(
            !capability.accepts(&CapabilityValue::LightingEffect(LightingEffect {
                mode: LightingEffectMode::Move,
                speed_ms: 2_000,
                remaining_seconds: 0,
                direction: None,
                palette: Vec::new(),
            }))
        );
        assert!(
            !capability.accepts(&CapabilityValue::LightingEffect(LightingEffect {
                mode: LightingEffectMode::Morph,
                speed_ms: 2_000,
                remaining_seconds: 0,
                direction: None,
                palette: Vec::new(),
            }))
        );
        assert!(
            !capability.accepts(&CapabilityValue::LightingEffect(LightingEffect {
                mode: LightingEffectMode::Morph,
                speed_ms: 2_000,
                remaining_seconds: 0,
                direction: None,
                palette: vec![LightColor {
                    hue: 30.0,
                    saturation: 80.0,
                    brightness: 60.0,
                    kelvin: 3_500,
                }],
            }))
        );
    }
}
