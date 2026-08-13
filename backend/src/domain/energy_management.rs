use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyMeterPlacement {
    WholeHome,
    Panel,
    Circuit,
    Appliance,
}

impl EnergyMeterPlacement {
    pub(crate) const fn as_database_value(self) -> &'static str {
        match self {
            Self::WholeHome => "whole_home",
            Self::Panel => "panel",
            Self::Circuit => "circuit",
            Self::Appliance => "appliance",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyMeterSetup {
    pub device_id: Uuid,
    pub placement: EnergyMeterPlacement,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyMeterSetupChange {
    pub recorded_at: DateTime<Utc>,
    pub placement: EnergyMeterPlacement,
    pub label: Option<String>,
    pub parent_device_id: Option<Uuid>,
    pub parent_device_name: Option<String>,
    pub room_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct UpdateEnergyMeterSetupInput {
    pub placement: EnergyMeterPlacement,
    pub label: Option<String>,
    pub parent_device_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyMeterQualityStatus {
    New,
    Learning,
    Ready,
    Unusual,
    Silent,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterParentSuggestion {
    pub parent_device_id: Uuid,
    pub parent_name: String,
    pub confidence_percent: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterQuality {
    pub device_id: Uuid,
    pub status: EnergyMeterQualityStatus,
    pub first_recorded_at: Option<DateTime<Utc>>,
    pub last_recorded_at: Option<DateTime<Utc>>,
    pub recording_coverage_percent: f64,
    pub suggested_parent: Option<EnergyMeterParentSuggestion>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyDataIssueSeverity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyDataIssue {
    pub code: String,
    pub severity: EnergyDataIssueSeverity,
    pub title: String,
    pub detail: String,
    pub device_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyCoverageReport {
    pub score_percent: f64,
    pub live_measured_percent: f64,
    pub modelled_percent: f64,
    pub recording_coverage_percent: f64,
    pub assigned_percent: f64,
    pub unknown_power_w: f64,
    pub issues: Vec<EnergyDataIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyTariffSchedulePeriod {
    pub id: String,
    pub label: String,
    pub start_minute: u16,
    pub end_minute: u16,
    pub weekdays: Vec<u8>,
    pub unit_rate_minor_per_kwh: f64,
}
