use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct RadioStation {
    pub id: String,
    pub name: String,
    pub homepage: Option<String>,
    pub artwork_url: Option<String>,
    pub tags: Vec<String>,
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub language: Option<String>,
    pub codec: String,
    pub bitrate_kbps: Option<u32>,
    pub votes: u32,
    pub click_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RadioFacet {
    pub value: String,
    pub label: String,
    pub station_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RadioFacets {
    pub tags: Vec<RadioFacet>,
    pub languages: Vec<RadioFacet>,
    pub countries: Vec<RadioFacet>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct RadioPlayback {
    pub url: String,
    pub mime_type: String,
}
