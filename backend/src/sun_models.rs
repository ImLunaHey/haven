use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SunHorizonState {
    AboveHorizon,
    BelowHorizon,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct SunOverview {
    pub generated_at: DateTime<Utc>,
    pub state: SunHorizonState,
    pub elevation: f64,
    pub azimuth: f64,
    pub rising: bool,
    pub next_dawn: Option<DateTime<Utc>>,
    pub next_sunrise: Option<DateTime<Utc>>,
    pub next_noon: Option<DateTime<Utc>>,
    pub next_sunset: Option<DateTime<Utc>>,
    pub next_dusk: Option<DateTime<Utc>>,
    pub next_midnight: Option<DateTime<Utc>>,
}
