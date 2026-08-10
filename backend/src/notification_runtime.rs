use crate::{
    AppState,
    activity_runtime::record_activity,
    config,
    domain::{
        Notification, NotificationDeliverySettings, RealtimeEvent, UpdateNotificationDeliveryInput,
    },
    integrations,
};
use axum::{Json, extract::State, http::StatusCode};
use chrono::{Duration, Timelike, Utc};
use serde::Serialize;
use std::sync::Arc;

pub(crate) async fn test_notification_delivery(
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let notifications = state.config.load().notifications.clone();
    if !notifications.brrr.enabled
        && !notifications
            .providers
            .iter()
            .any(|provider| provider.enabled)
    {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let message = "Haven notifications are connected.";
    store_internal_notification(&state, message).await;
    deliver_external_notification(&state, message)
        .await
        .map(|()| StatusCode::OK)
        .map_err(|_| StatusCode::BAD_GATEWAY)
}

fn notification_delivery_snapshot(
    config: &config::Config,
    config_writable: bool,
) -> NotificationDeliverySettings {
    let brrr = &config.notifications.brrr;
    NotificationDeliverySettings {
        config_writable,
        enabled: brrr.enabled,
        webhook_configured: !brrr.webhook_key.trim().is_empty(),
        title: brrr.title.clone(),
        sound: brrr.sound.clone(),
        interruption_level: brrr.interruption_level.clone(),
        quiet_hours_interruption_level: brrr.quiet_hours_interruption_level.clone(),
        critical_volume: brrr.critical_volume,
        max_attempts: brrr.max_attempts,
        retry_seconds: brrr.retry_seconds,
        expiration_minutes: brrr.expiration_minutes,
    }
}

pub(crate) async fn notification_delivery_settings(
    State(state): State<AppState>,
) -> Json<NotificationDeliverySettings> {
    let config = state.config.load();
    Json(notification_delivery_snapshot(
        &config,
        state.config_path.is_some(),
    ))
}

pub(crate) async fn update_notification_delivery_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateNotificationDeliveryInput>,
) -> Result<Json<NotificationDeliverySettings>, (StatusCode, String)> {
    if input.title.trim().is_empty()
        || input.title.len() > 80
        || input.sound.trim().is_empty()
        || input.sound.len() > 80
        || input
            .webhook_key
            .as_ref()
            .is_some_and(|key| key.len() > 512)
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Notification title, sound, or webhook key is invalid.".into(),
        ));
    }
    let _guard = state.config_write_lock.lock().await;
    let path = state.config_path.as_ref().cloned().ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing notification delivery."
                .into(),
        )
    })?;
    let mut next = (*state.config.load_full()).clone();
    let brrr = &mut next.notifications.brrr;
    brrr.enabled = input.enabled;
    if input.clear_webhook {
        brrr.webhook_key.clear();
    } else if let Some(key) = input.webhook_key {
        brrr.webhook_key = key.trim().to_owned();
    }
    brrr.title = input.title.trim().to_owned();
    brrr.sound = input.sound.trim().to_owned();
    brrr.interruption_level = input.interruption_level;
    brrr.quiet_hours_interruption_level = input.quiet_hours_interruption_level;
    brrr.critical_volume = input.critical_volume;
    brrr.max_attempts = input.max_attempts;
    brrr.retry_seconds = input.retry_seconds;
    brrr.expiration_minutes = input.expiration_minutes;
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<config::Config, anyhow::Error>(next)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "notification delivery configuration updated");
    Ok(Json(notification_delivery_snapshot(&saved, true)))
}

#[derive(Serialize)]
struct BrrrNotification<'a> {
    title: &'a str,
    message: &'a str,
    thread_id: &'static str,
    sound: &'a str,
    interruption_level: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    volume: Option<f64>,
    expiration_date: String,
}

pub(crate) async fn deliver_external_notification(
    state: &AppState,
    message: &str,
) -> Result<(), String> {
    let notifications = state.config.load().notifications.clone();
    let configured = usize::from(notifications.brrr.enabled)
        + notifications
            .providers
            .iter()
            .filter(|provider| provider.enabled)
            .count();
    if configured == 0 {
        return Ok(());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|error| error.to_string())?;
    let mut delivered = 0_usize;
    let mut errors = Vec::new();

    if notifications.brrr.enabled {
        match deliver_brrr_notification(state, &client, &notifications.brrr, message).await {
            Ok((attempt, interruption_level)) => {
                delivered += 1;
                record_activity(
                    state,
                    "notification",
                    "Alert delivered".into(),
                    format!("Routed as {interruption_level} through brrr."),
                    if attempt == 1 {
                        "Delivered on the first attempt.".into()
                    } else {
                        format!("Delivered after {attempt} attempts.")
                    },
                )
                .await;
            }
            Err(error) => errors.push(format!("brrr: {error}")),
        }
    }

    for provider in notifications
        .providers
        .iter()
        .filter(|provider| provider.enabled)
    {
        let domain = integrations::notifications::provider_domain(provider.kind);
        match integrations::notifications::send(
            &client,
            provider,
            &notifications.brrr.title,
            message,
        )
        .await
        {
            Ok(()) => {
                delivered += 1;
                record_activity(
                    state,
                    "notification",
                    "Alert delivered".into(),
                    format!("Routed through {domain}."),
                    format!("Provider route {} confirmed delivery.", provider.id),
                )
                .await;
            }
            Err(error) => {
                tracing::warn!(provider_id = %provider.id, domain, error = %error, "notification provider delivery failed");
                errors.push(format!("{domain} ({}): {error}", provider.id));
            }
        }
    }

    if delivered > 0 {
        return Ok(());
    }

    let last_error = errors.join("; ");
    tracing::warn!(error = %last_error, "all external notification deliveries failed");
    record_activity(
        state,
        "notification",
        "Alert stayed in Haven".into(),
        "External delivery could not be confirmed.".into(),
        "Haven kept the alert locally and will continue normal monitoring.".into(),
    )
    .await;
    Err(last_error)
}

async fn deliver_brrr_notification(
    state: &AppState,
    client: &reqwest::Client,
    config: &config::BrrrConfig,
    message: &str,
) -> Result<(u8, String), String> {
    let household = state.config.load().household.clone();
    let interruption_level =
        notification_interruption_level(message, config, &household, Utc::now().hour());
    let payload = BrrrNotification {
        title: &config.title,
        message,
        thread_id: "haven-home",
        sound: &config.sound,
        interruption_level,
        volume: (interruption_level == "critical").then_some(config.critical_volume),
        expiration_date: (Utc::now() + Duration::minutes(config.expiration_minutes)).to_rfc3339(),
    };
    let mut last_error = "notification delivery failed".to_owned();
    for attempt in 1..=config.max_attempts {
        match client
            .post("https://api.brrr.now/v1/send")
            .bearer_auth(&config.webhook_key)
            .json(&payload)
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => {
                tracing::debug!(attempt, interruption_level, "brrr notification delivered");
                return Ok((attempt, interruption_level.to_owned()));
            }
            Ok(response) => {
                let status = response.status();
                last_error = format!("brrr rejected the alert ({status})");
                if status.is_client_error() && status.as_u16() != 429 {
                    break;
                }
            }
            Err(error) => last_error = error.to_string(),
        }
        if attempt < config.max_attempts {
            let delay = config
                .retry_seconds
                .saturating_mul(2_u64.pow(u32::from(attempt - 1)));
            tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
        }
    }
    tracing::warn!(error = %last_error, "brrr notification delivery failed");
    Err(last_error)
}

fn notification_interruption_level<'a>(
    message: &str,
    config: &'a config::BrrrConfig,
    household: &config::HouseholdConfig,
    hour: u32,
) -> &'a str {
    let normalized = message.to_ascii_lowercase();
    if config
        .critical_keywords
        .iter()
        .any(|keyword| normalized.contains(&keyword.to_ascii_lowercase()))
    {
        return "critical";
    }
    if config
        .time_sensitive_keywords
        .iter()
        .any(|keyword| normalized.contains(&keyword.to_ascii_lowercase()))
    {
        return "time-sensitive";
    }
    let quiet = if household.quiet_hours_start <= household.quiet_hours_end {
        (household.quiet_hours_start..household.quiet_hours_end).contains(&hour)
    } else {
        hour >= household.quiet_hours_start || hour < household.quiet_hours_end
    };
    if quiet {
        &config.quiet_hours_interruption_level
    } else {
        &config.interruption_level
    }
}

pub(crate) async fn create_notification(state: &AppState, message: String) {
    store_internal_notification(state, &message).await;
    let state = state.clone();
    tokio::spawn(async move {
        let _ = deliver_external_notification(&state, &message).await;
    });
}

pub(crate) async fn store_internal_notification(state: &AppState, message: &str) {
    let item = Notification {
        id: uuid::Uuid::new_v4(),
        message: message.into(),
        read: false,
        created_at: Utc::now(),
    };
    let id = item.id;
    let timestamp = item.created_at;
    let mut items = state.notifications.write().await;
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(item);
    drop(items);
    let _ = state.tx.send(RealtimeEvent::AlertCreated {
        id,
        message: message.into(),
        timestamp,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_respect_quiet_hours_but_never_silence_critical_alerts() {
        let delivery = config::BrrrConfig::default();
        let household = config::HouseholdConfig {
            quiet_hours_start: 22,
            quiet_hours_end: 7,
            ..config::HouseholdConfig::default()
        };
        assert_eq!(
            notification_interruption_level("Laundry finished", &delivery, &household, 23),
            "passive"
        );
        assert_eq!(
            notification_interruption_level(
                "Smoke detected in the kitchen",
                &delivery,
                &household,
                23,
            ),
            "critical"
        );
        assert_eq!(
            notification_interruption_level(
                "Front door has been open for ten minutes",
                &delivery,
                &household,
                23,
            ),
            "time-sensitive"
        );
    }

    #[test]
    fn settings_report_secret_presence_without_returning_the_key() {
        let mut config = config::Config::default();
        config.notifications.brrr.enabled = true;
        config.notifications.brrr.webhook_key = "br_private_key_material".into();
        let settings = notification_delivery_snapshot(&config, true);
        assert!(settings.enabled);
        assert!(settings.webhook_configured);
        assert!(
            !serde_json::to_string(&settings)
                .expect("serialize settings")
                .contains("private_key_material")
        );
    }
}
