use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::EnergyRole;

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
    pub battery_power_w: f64,
    pub battery_charge_percent: Option<f64>,
    pub energy_today_kwh: f64,
    pub self_sufficiency_percent: Option<f64>,
    pub sources: Vec<EnergySource>,
    pub devices: Vec<EnergyBreakdown>,
    pub rooms: Vec<EnergyBreakdown>,
}
