use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Notification {
    pub id: Uuid,
    #[serde(default = "default_title")]
    pub title: String,
    pub message: String,
    #[serde(default)]
    pub priority: NotificationPriority,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

fn default_title() -> String {
    "Haven".into()
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPriority {
    Low,
    #[default]
    Normal,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DeliveryNotification {
    pub title: String,
    pub message: String,
    pub priority: NotificationPriority,
    pub sound: String,
    pub critical_volume: f64,
    pub expires_at: DateTime<Utc>,
    pub max_attempts: u8,
    pub retry_seconds: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum NotificationDestinationKind {
    Brrr,
    Discord,
    Slack,
    TelegramBot,
    Pushover,
    Pushbullet,
    Ntfy,
    Apprise,
    Mailgun,
    Sendgrid,
    TwilioSms,
    ClicksendSms,
    Simplepush,
    Pushsafer,
    SignalMessenger,
    Matrix,
    Mastodon,
    Prowl,
    Join,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum NotificationFeature {
    Title,
    Priority,
    Sound,
    Expiry,
    ReliableDelivery,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NotificationDestination {
    pub id: String,
    pub enabled: bool,
    pub kind: NotificationDestinationKind,
    pub configured: bool,
    pub editable: bool,
    pub features: Vec<NotificationFeature>,
    pub base_url: Option<String>,
    pub recipient: Option<String>,
    pub topic: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct NotificationPolicySettings {
    pub config_writable: bool,
    pub title: String,
    pub default_priority: NotificationPriority,
    pub quiet_hours_priority: NotificationPriority,
    pub critical_keywords: Vec<String>,
    pub high_priority_keywords: Vec<String>,
    pub sound: String,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct UpdateNotificationPolicyInput {
    pub title: String,
    pub default_priority: NotificationPriority,
    pub quiet_hours_priority: NotificationPriority,
    pub critical_keywords: Vec<String>,
    pub high_priority_keywords: Vec<String>,
    pub sound: String,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct NotificationDestinations {
    pub config_writable: bool,
    pub destinations: Vec<NotificationDestination>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct UpsertNotificationDestinationInput {
    pub enabled: bool,
    pub kind: NotificationDestinationKind,
    pub base_url: Option<String>,
    pub token: Option<String>,
    pub secret: Option<String>,
    pub recipient: Option<String>,
    pub topic: Option<String>,
}
