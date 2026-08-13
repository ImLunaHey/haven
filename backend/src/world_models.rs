use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct WorldOverview {
    pub generated_at: DateTime<Utc>,
    pub events: Vec<WorldEvent>,
    pub transport: Option<TflOverview>,
    pub rail: Vec<RailOverview>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct WorldEvent {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub severity: String,
    pub latitude: f64,
    pub longitude: f64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct TflOverview {
    pub generated_at: DateTime<Utc>,
    pub status: String,
    pub lines: Vec<TflLineStatus>,
    pub vehicles: Vec<TflVehicle>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct TflLineStatus {
    pub id: String,
    pub name: String,
    pub color: String,
    pub severity: i32,
    pub status: String,
    pub reason: Option<String>,
    pub routes: Vec<Vec<TflRoutePoint>>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct TflRoutePoint {
    pub station_id: String,
    pub station_name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct TflVehicle {
    pub id: String,
    pub line_id: String,
    pub line_name: String,
    pub color: String,
    pub station_name: String,
    pub destination_name: String,
    pub current_location: String,
    pub latitude: f64,
    pub longitude: f64,
    pub time_to_station: i64,
    pub expected_arrival: Option<DateTime<Utc>>,
    pub position_basis: String,
    pub route: Vec<TflStopPrediction>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct TflStopPrediction {
    pub station_id: String,
    pub station_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub time_to_station: i64,
    pub expected_arrival: Option<DateTime<Utc>>,
    pub platform_name: String,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct RailOverview {
    pub provider_id: String,
    pub provider_name: String,
    pub attribution_url: String,
    pub generated_at: DateTime<Utc>,
    pub status: String,
    pub vehicles: Vec<RailVehicle>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct RailVehicle {
    pub id: String,
    pub route_id: String,
    pub route_name: String,
    pub color: String,
    pub station_name: String,
    pub destination_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub time_to_station: i64,
    pub expected_arrival: Option<DateTime<Utc>>,
    pub position_basis: String,
    pub route: Vec<RailStopPrediction>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct RailStopPrediction {
    pub station_id: String,
    pub station_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub time_to_station: i64,
    pub expected_arrival: Option<DateTime<Utc>>,
    pub platform_name: String,
}
