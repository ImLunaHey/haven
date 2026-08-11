use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct GoogleTtsInfo {
    pub enabled: bool,
    pub default_language: String,
    pub default_tld: String,
    pub supported_languages: Vec<String>,
    pub suggested_tlds: Vec<String>,
    pub renderer_automation_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TtsSynthesisInput {
    pub text: String,
    pub language: Option<String>,
    pub tld: Option<String>,
    #[serde(default)]
    pub slow: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct TtsSynthesis {
    pub id: Uuid,
    pub audio_url: String,
    pub mime_type: String,
    pub expires_at: DateTime<Utc>,
}
