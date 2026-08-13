use crate::{
    AppState,
    activity_runtime::record_activity,
    config,
    domain::{DeliveryNotification, Notification, NotificationPriority, RealtimeEvent},
    integrations, notification_policy,
};
use chrono::Utc;
use serde::Serialize;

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
    notification: &DeliveryNotification,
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
    let mut results = Vec::new();
    if notifications.brrr.enabled {
        results.push(deliver_brrr_route(state, &client, &notifications.brrr, notification).await);
    }
    for provider in notifications
        .providers
        .iter()
        .filter(|provider| provider.enabled)
    {
        results.push(deliver_provider_route(state, &client, provider, notification).await);
    }
    if results.iter().any(Result::is_ok) {
        return Ok(());
    }
    let last_error = results
        .into_iter()
        .filter_map(Result::err)
        .collect::<Vec<_>>()
        .join("; ");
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

async fn deliver_brrr_route(
    state: &AppState,
    client: &reqwest::Client,
    config: &config::BrrrConfig,
    notification: &DeliveryNotification,
) -> Result<(), String> {
    let attempt = deliver_brrr_notification(client, config, notification)
        .await
        .map_err(|error| format!("brrr: {error}"))?;
    let outcome = if attempt == 1 {
        "Delivered on the first attempt.".into()
    } else {
        format!("Delivered after {attempt} attempts.")
    };
    record_activity(
        state,
        "notification",
        "Alert delivered".into(),
        format!("Routed as {:?} through brrr.", notification.priority),
        outcome,
    )
    .await;
    Ok(())
}

async fn deliver_provider_route(
    state: &AppState,
    client: &reqwest::Client,
    provider: &config::NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<(), String> {
    let domain = integrations::notifications::provider_domain(provider.kind);
    if let Err(error) = integrations::notifications::send(client, provider, notification).await {
        tracing::warn!(provider_id = %provider.id, domain, error = %error, "notification provider delivery failed");
        return Err(format!("{domain} ({}): {error}", provider.id));
    }
    record_activity(
        state,
        "notification",
        "Alert delivered".into(),
        format!("Routed through {domain}."),
        format!("Provider route {} confirmed delivery.", provider.id),
    )
    .await;
    Ok(())
}

pub(crate) async fn deliver_brrr_notification(
    client: &reqwest::Client,
    config: &config::BrrrConfig,
    notification: &DeliveryNotification,
) -> Result<u8, String> {
    let interruption_level = match notification.priority {
        NotificationPriority::Low => "passive",
        NotificationPriority::Normal => "active",
        NotificationPriority::High => "time-sensitive",
        NotificationPriority::Critical => "critical",
    };
    let payload = BrrrNotification {
        title: &notification.title,
        message: &notification.message,
        thread_id: "haven-home",
        sound: &notification.sound,
        interruption_level,
        volume: (notification.priority == NotificationPriority::Critical)
            .then_some(notification.critical_volume),
        expiration_date: notification.expires_at.to_rfc3339(),
    };
    let mut last_error = "notification delivery failed".to_owned();
    for attempt in 1..=notification.max_attempts {
        match client
            .post("https://api.brrr.now/v1/send")
            .bearer_auth(&config.webhook_key)
            .json(&payload)
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => {
                tracing::debug!(attempt, interruption_level, "brrr notification delivered");
                return Ok(attempt);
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
        if attempt < notification.max_attempts && Utc::now() < notification.expires_at {
            let delay = notification
                .retry_seconds
                .saturating_mul(2_u64.pow(u32::from(attempt - 1)));
            tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
        }
    }
    tracing::warn!(error = %last_error, "brrr notification delivery failed");
    Err(last_error)
}

pub(crate) async fn create_notification(state: &AppState, message: String) {
    create_rich_notification(state, None, message, None).await;
}

pub(crate) async fn create_rich_notification(
    state: &AppState,
    title: Option<String>,
    message: String,
    priority: Option<NotificationPriority>,
) {
    let notification = notification_policy::delivery_notification(
        &state.config.load(),
        title.as_deref(),
        &message,
        priority,
        Utc::now(),
    );
    store_internal_notification(state, &notification).await;
    let state = state.clone();
    tokio::spawn(async move {
        let _ = deliver_external_notification(&state, &notification).await;
    });
}

pub(crate) async fn store_internal_notification(
    state: &AppState,
    notification: &DeliveryNotification,
) {
    let item = Notification {
        id: uuid::Uuid::new_v4(),
        title: notification.title.clone(),
        message: notification.message.clone(),
        priority: notification.priority,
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
        message: notification.message.clone(),
        timestamp,
    });
}
