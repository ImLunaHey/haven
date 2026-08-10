use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct NotificationConfig {
    pub brrr: BrrrConfig,
    pub providers: Vec<NotificationProviderConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct NotificationProviderConfig {
    pub id: String,
    pub enabled: bool,
    pub kind: NotificationProviderKind,
    pub base_url: String,
    pub token: String,
    pub secret: String,
    pub sender: String,
    pub recipient: String,
    pub topic: String,
}

impl Default for NotificationProviderConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            enabled: false,
            kind: NotificationProviderKind::Ntfy,
            base_url: String::new(),
            token: String::new(),
            secret: String::new(),
            sender: String::new(),
            recipient: String::new(),
            topic: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationProviderKind {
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

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct BrrrConfig {
    pub enabled: bool,
    pub webhook_key: String,
    pub title: String,
    pub sound: String,
    pub interruption_level: String,
    pub quiet_hours_interruption_level: String,
    pub critical_keywords: Vec<String>,
    pub time_sensitive_keywords: Vec<String>,
    pub critical_volume: f64,
    pub max_attempts: u8,
    pub retry_seconds: u64,
    pub expiration_minutes: i64,
}

impl Default for BrrrConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            webhook_key: String::new(),
            title: "Haven".into(),
            sound: "default".into(),
            interruption_level: "active".into(),
            quiet_hours_interruption_level: "passive".into(),
            critical_keywords: vec![
                "smoke".into(),
                "carbon monoxide".into(),
                "fire".into(),
                "water leak".into(),
                "intruder".into(),
            ],
            time_sensitive_keywords: vec![
                "door has been open".into(),
                "battery is low".into(),
                "alarm".into(),
            ],
            critical_volume: 1.0,
            max_attempts: 3,
            retry_seconds: 2,
            expiration_minutes: 15,
        }
    }
}

pub(super) fn validate(config: &NotificationConfig, path: &Path) -> Result<()> {
    let mut provider_ids = HashSet::new();
    for provider in &config.providers {
        validate_provider(provider, &mut provider_ids, path)?;
    }
    validate_brrr(&config.brrr, path)
}

fn validate_provider(
    provider: &NotificationProviderConfig,
    provider_ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    let url_valid = provider.base_url.is_empty()
        || reqwest::Url::parse(&provider.base_url).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.username().is_empty()
                && url.password().is_none()
        });
    anyhow::ensure!(
        safe_id(&provider.id)
            && provider_ids.insert(provider.id.to_ascii_lowercase())
            && provider.base_url.len() <= 2_048
            && provider.token.len() <= 2_048
            && provider.secret.len() <= 2_048
            && provider.sender.len() <= 512
            && provider.recipient.len() <= 512
            && provider.topic.len() <= 512
            && url_valid,
        "{}: notification providers require unique safe IDs, bounded fields, and credential-free HTTP(S) base URLs",
        path.display()
    );
    anyhow::ensure!(
        !provider.enabled || route_complete(provider),
        "{}: enabled {:?} notification provider '{}' is missing required routing credentials",
        path.display(),
        provider.kind,
        provider.id
    );
    Ok(())
}

fn route_complete(provider: &NotificationProviderConfig) -> bool {
    let has_base = !provider.base_url.trim().is_empty();
    let has_token = !provider.token.trim().is_empty();
    let has_secret = !provider.secret.trim().is_empty();
    let has_sender = !provider.sender.trim().is_empty();
    let has_recipient = !provider.recipient.trim().is_empty();
    let has_topic = !provider.topic.trim().is_empty();
    match provider.kind {
        NotificationProviderKind::Discord | NotificationProviderKind::Slack => has_base,
        NotificationProviderKind::TelegramBot => has_token && has_recipient,
        NotificationProviderKind::Pushover => has_token && has_secret,
        NotificationProviderKind::Pushbullet
        | NotificationProviderKind::Simplepush
        | NotificationProviderKind::Pushsafer
        | NotificationProviderKind::Prowl => has_token,
        NotificationProviderKind::Ntfy => has_topic,
        NotificationProviderKind::Apprise => has_base && has_token,
        NotificationProviderKind::Mailgun => has_base && has_token && has_sender && has_recipient,
        NotificationProviderKind::Sendgrid => has_token && has_sender && has_recipient,
        NotificationProviderKind::TwilioSms => {
            has_token && has_secret && has_sender && has_recipient
        }
        NotificationProviderKind::ClicksendSms => has_token && has_sender && has_recipient,
        NotificationProviderKind::SignalMessenger => has_sender && has_recipient,
        NotificationProviderKind::Matrix => has_base && has_token && has_recipient,
        NotificationProviderKind::Mastodon => has_base && has_token,
        NotificationProviderKind::Join => has_token && has_recipient,
    }
}

fn validate_brrr(config: &BrrrConfig, path: &Path) -> Result<()> {
    if config.enabled {
        anyhow::ensure!(
            config.webhook_key.starts_with("br_") && config.webhook_key.len() >= 16,
            "{}: enabled brrr notifications require a webhook key from the brrr app",
            path.display()
        );
    }
    let valid_interruption =
        |value: &str| matches!(value, "passive" | "active" | "time-sensitive" | "critical");
    anyhow::ensure!(
        valid_interruption(&config.interruption_level)
            && valid_interruption(&config.quiet_hours_interruption_level)
            && (0.0..=1.0).contains(&config.critical_volume)
            && (1..=5).contains(&config.max_attempts)
            && (1..=60).contains(&config.retry_seconds)
            && (1..=1_440).contains(&config.expiration_minutes),
        "{}: brrr routing, retry, volume, or expiration settings are invalid",
        path.display()
    );
    Ok(())
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_-".contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn brrr_requires_a_webhook_key_when_enabled() {
        let configured: Config = toml::from_str(
            "[notifications.brrr]\nenabled = true\nwebhook_key = 'br_usr_1234567890123456'",
        )
        .expect("valid notification config");
        assert_eq!(configured.notifications.brrr.title, "Haven");
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let missing: Config =
            toml::from_str("[notifications.brrr]\nenabled = true").expect("valid TOML shape");
        assert!(missing.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn provider_routes_are_hot_reloadable_and_validated() {
        let configured: Config = toml::from_str(
            r#"[[notifications.providers]]
id = "family"
enabled = true
kind = "ntfy"
base_url = "https://ntfy.example.test"
topic = "haven"

[[notifications.providers]]
id = "chat"
enabled = true
kind = "discord"
base_url = "https://discord.example.test/webhook""#,
        )
        .expect("valid provider config");
        assert_eq!(configured.notifications.providers.len(), 2);
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let duplicate: Config = toml::from_str(
            r#"[[notifications.providers]]
id = "chat"
kind = "discord"

[[notifications.providers]]
id = "CHAT"
kind = "slack""#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());

        let incomplete: Config = toml::from_str(
            r#"[[notifications.providers]]
id = "sms"
enabled = true
kind = "twilio_sms"
token = "account-sid""#,
        )
        .expect("valid TOML shape");
        assert!(incomplete.validate(Path::new("test.toml")).is_err());
    }
}
