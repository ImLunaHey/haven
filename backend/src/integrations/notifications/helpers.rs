use anyhow::{Context, Result, bail};
use reqwest::Url;

use crate::{
    config::NotificationProviderConfig,
    domain::{DeliveryNotification, NotificationPriority},
};

pub(super) fn required<'a>(value: &'a str, label: &str) -> Result<&'a str> {
    if value.trim().is_empty() {
        bail!("missing {label}");
    }
    Ok(value.trim())
}

pub(super) fn required_url(provider: &NotificationProviderConfig) -> Result<&str> {
    required(&provider.base_url, "base URL")
}

pub(super) fn default_base<'a>(
    provider: &'a NotificationProviderConfig,
    fallback: &'a str,
) -> &'a str {
    if provider.base_url.trim().is_empty() {
        fallback
    } else {
        provider.base_url.trim_end_matches('/')
    }
}

pub(super) fn path_url(base: &str, segments: &[&str]) -> Result<Url> {
    let mut url = Url::parse(base).context("invalid provider URL")?;
    let mut path = url
        .path_segments_mut()
        .map_err(|()| anyhow::anyhow!("provider URL cannot contain path segments"))?;
    path.pop_if_empty();
    for segment in segments {
        path.push(segment);
    }
    drop(path);
    Ok(url)
}

pub(super) fn plain_text(notification: &DeliveryNotification) -> String {
    format!(
        "[{}] {}\n{}",
        priority_label(notification.priority),
        notification.title,
        notification.message
    )
}

pub(super) fn decorated_title(notification: &DeliveryNotification) -> String {
    format!(
        "[{}] {}",
        priority_label(notification.priority),
        notification.title
    )
}

pub(super) fn priority_label(priority: NotificationPriority) -> &'static str {
    match priority {
        NotificationPriority::Low => "Low",
        NotificationPriority::Normal => "Normal",
        NotificationPriority::High => "High",
        NotificationPriority::Critical => "Critical",
    }
}

pub(super) fn integer_priority(priority: NotificationPriority) -> &'static str {
    match priority {
        NotificationPriority::Low => "-1",
        NotificationPriority::Normal => "0",
        NotificationPriority::High => "1",
        NotificationPriority::Critical => "2",
    }
}

pub(super) fn lifetime_seconds(notification: &DeliveryNotification) -> i64 {
    (notification.expires_at - chrono::Utc::now())
        .num_seconds()
        .max(1)
}

pub(super) fn lifetime_minutes(notification: &DeliveryNotification) -> i64 {
    ((lifetime_seconds(notification) + 59) / 60).clamp(1, 43_200)
}
