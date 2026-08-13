use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    EnergyCoverageReport, EnergyMeterQuality, EnergyMeterSetup, EnergyMeterSetupChange, EnergyRole,
    EnergyTariffSchedulePeriod, RecordingMissingReason, RecordingState,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyForecastConfidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyForecastPoint {
    pub timestamp: DateTime<Utc>,
    pub power_w: Option<f64>,
    pub measured_power_w: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub known_power_w: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub recorded_coverage_percent: Option<f64>,
    pub estimated_power_w: Option<f64>,
    pub lower_power_w: Option<f64>,
    pub upper_power_w: Option<f64>,
    pub duration_hours: u32,
    pub recording_state: RecordingState,
    pub missing_reason: Option<RecordingMissingReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyProjection {
    pub scope_id: Uuid,
    pub name: String,
    pub confidence: EnergyForecastConfidence,
    pub learned_days: u32,
    pub next_24h_kwh: f64,
    pub next_7d_kwh: f64,
    pub next_30d_kwh: f64,
    pub points: Vec<EnergyForecastPoint>,
    pub points_7d: Vec<EnergyForecastPoint>,
    pub points_30d: Vec<EnergyForecastPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyForecast {
    pub generated_at: DateTime<Utc>,
    pub timezone: String,
    pub home: EnergyProjection,
    pub rooms: Vec<EnergyProjection>,
    pub meters: Vec<EnergyProjection>,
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
    pub measured_power_w: f64,
    pub estimated_power_w: f64,
    pub energy_today_kwh: Option<f64>,
    pub share_percent: f64,
    pub home_contribution_w: f64,
    pub parent_device_id: Option<Uuid>,
    pub parent_device_name: Option<String>,
    pub downstream_unmetered_w: f64,
    pub metering_warning: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyMeterLink {
    pub parent_device_id: Uuid,
    pub child_device_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterCandidate {
    pub device_id: Uuid,
    pub name: String,
    pub room_name: String,
    pub power_w: f64,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterTopology {
    pub config_writable: bool,
    pub meters: Vec<EnergyMeterCandidate>,
    pub links: Vec<EnergyMeterLink>,
    pub setups: Vec<EnergyMeterSetup>,
    pub quality: Vec<EnergyMeterQuality>,
    pub coverage: EnergyCoverageReport,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct UpdateEnergyMeterLinksInput {
    pub links: Vec<EnergyMeterLink>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyMeterStatus {
    Collecting,
    Live,
    Silent,
    Unusual,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterHistoryPoint {
    pub timestamp: DateTime<Utc>,
    pub measured_power_w: Option<f64>,
    pub estimated_power_w: Option<f64>,
    pub duration_minutes: u32,
    pub recording_state: RecordingState,
    pub missing_reason: Option<RecordingMissingReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterStatistics {
    pub minimum_power_w: Option<f64>,
    pub average_power_w: Option<f64>,
    pub peak_power_w: Option<f64>,
    pub always_on_power_w: Option<f64>,
    pub energy_kwh: Option<f64>,
    pub previous_energy_kwh: Option<f64>,
    pub change_percent: Option<f64>,
    pub usage_cost_minor: Option<f64>,
    pub standby_cost_minor_per_month: Option<f64>,
    pub recorded_coverage_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyMeterRelation {
    pub device_id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyMeterTopologyChange {
    pub recorded_at: DateTime<Utc>,
    pub parent_device_id: Option<Uuid>,
    pub parent_device_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyMeterDetail {
    pub device_id: Uuid,
    pub name: String,
    pub room_name: String,
    pub available: bool,
    pub current_power_w: f64,
    pub home_contribution_w: f64,
    pub downstream_unmetered_w: f64,
    pub parent: Option<EnergyMeterRelation>,
    pub children: Vec<EnergyMeterRelation>,
    pub setup: Option<EnergyMeterSetup>,
    pub status: EnergyMeterStatus,
    pub status_message: String,
    pub last_recorded_at: Option<DateTime<Utc>>,
    pub range: String,
    pub unit_rate_minor_per_kwh: f64,
    pub currency: String,
    pub statistics: EnergyMeterStatistics,
    pub points: Vec<EnergyMeterHistoryPoint>,
    pub forecast: Vec<EnergyMeterHistoryPoint>,
    pub hierarchy_changes: Vec<EnergyMeterTopologyChange>,
    pub setup_changes: Vec<EnergyMeterSetupChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnergyOverview {
    pub generated_at: DateTime<Utc>,
    pub home_consumption_w: f64,
    pub measured_consumption_w: f64,
    pub estimated_consumption_w: f64,
    pub solar_generation_w: f64,
    pub grid_import_w: f64,
    pub grid_export_w: f64,
    pub grid_power_calculated: bool,
    pub battery_power_w: f64,
    pub battery_charge_percent: Option<f64>,
    pub energy_today_kwh: Option<f64>,
    pub self_sufficiency_percent: Option<f64>,
    pub sources: Vec<EnergySource>,
    pub devices: Vec<EnergyBreakdown>,
    pub rooms: Vec<EnergyBreakdown>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyTariffSettings {
    pub provider: Option<String>,
    pub unit_rate_pence_per_kwh: Option<f64>,
    #[serde(default)]
    pub standing_charge_pence_per_day: Option<f64>,
    #[serde(default)]
    pub monthly_budget_pence: Option<f64>,
    #[serde(default)]
    pub scheduled_rates: Vec<EnergyTariffSchedulePeriod>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct UpdateEnergyTariffInput {
    pub provider: Option<String>,
    pub unit_rate_pence_per_kwh: Option<f64>,
    #[serde(default)]
    pub standing_charge_pence_per_day: Option<f64>,
    #[serde(default)]
    pub monthly_budget_pence: Option<f64>,
    #[serde(default)]
    pub scheduled_rates: Vec<EnergyTariffSchedulePeriod>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EnergyTariffProviderKind {
    PriceCap,
    Manual,
    Tibber,
    Octopus,
    OpenEnergy,
    EsiosPvpc,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
pub struct EnergyTariffProvider {
    pub id: String,
    pub name: String,
    pub kind: EnergyTariffProviderKind,
    pub configured: bool,
    pub provides_forecast: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyTariffRate {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub unit_rate_minor_per_kwh: f64,
    pub estimated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(export)]
pub struct EnergyTariff {
    pub provider_id: String,
    pub provider_name: String,
    pub kind: EnergyTariffProviderKind,
    pub currency: String,
    pub unit_rate_minor_per_kwh: f64,
    pub standing_charge_minor_per_day: f64,
    pub estimated: bool,
    pub status: Option<String>,
    pub rates: Vec<EnergyTariffRate>,
    pub updated_at: DateTime<Utc>,
}
