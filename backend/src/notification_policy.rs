use crate::{
    config::Config,
    domain::{DeliveryNotification, NotificationPriority},
};
use chrono::{DateTime, Duration, Timelike, Utc};

pub(crate) fn delivery_notification(
    config: &Config,
    title: Option<&str>,
    message: &str,
    explicit_priority: Option<NotificationPriority>,
    now: DateTime<Utc>,
) -> DeliveryNotification {
    let policy = config.notifications.effective_policy();
    let priority = explicit_priority.unwrap_or_else(|| inferred_priority(config, message, now));
    DeliveryNotification {
        title: title
            .filter(|title| !title.trim().is_empty())
            .unwrap_or(&policy.title)
            .trim()
            .to_owned(),
        message: message.to_owned(),
        priority,
        sound: policy.sound,
        critical_volume: policy.critical_volume,
        expires_at: now + Duration::minutes(policy.expiration_minutes),
        max_attempts: policy.max_attempts,
        retry_seconds: policy.retry_seconds,
    }
}

fn inferred_priority(config: &Config, message: &str, now: DateTime<Utc>) -> NotificationPriority {
    let policy = config.notifications.effective_policy();
    let normalized = message.to_ascii_lowercase();
    if matches_keyword(&normalized, &policy.critical_keywords) {
        return NotificationPriority::Critical;
    }
    if matches_keyword(&normalized, &policy.high_priority_keywords) {
        return NotificationPriority::High;
    }
    let household = &config.household;
    let hour = now.time().hour();
    let quiet = if household.quiet_hours_start <= household.quiet_hours_end {
        (household.quiet_hours_start..household.quiet_hours_end).contains(&hour)
    } else {
        hour >= household.quiet_hours_start || hour < household.quiet_hours_end
    };
    if quiet {
        policy.quiet_hours_priority
    } else {
        policy.default_priority
    }
}

fn matches_keyword(message: &str, keywords: &[String]) -> bool {
    keywords
        .iter()
        .any(|keyword| message.contains(&keyword.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn explicit_priority_wins_over_keywords_and_quiet_hours() {
        let config = Config::default();
        let now = Utc.with_ymd_and_hms(2026, 8, 13, 23, 0, 0).unwrap();
        let notification = delivery_notification(
            &config,
            Some("Laundry"),
            "Smoke detector test",
            Some(NotificationPriority::Normal),
            now,
        );
        assert_eq!(notification.title, "Laundry");
        assert_eq!(notification.priority, NotificationPriority::Normal);
    }

    #[test]
    fn critical_keywords_override_quiet_hour_priority() {
        let mut config = Config::default();
        config.household.quiet_hours_start = 22;
        config.household.quiet_hours_end = 7;
        let now = Utc.with_ymd_and_hms(2026, 8, 13, 23, 0, 0).unwrap();
        let notification = delivery_notification(&config, None, "Smoke detected", None, now);
        assert_eq!(notification.priority, NotificationPriority::Critical);
    }
}
