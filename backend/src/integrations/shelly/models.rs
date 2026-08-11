use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ShellyCandidate {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: Option<String>,
    pub generation: Option<u8>,
}
