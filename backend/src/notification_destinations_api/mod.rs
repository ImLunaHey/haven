use crate::{
    AppState,
    activity_runtime::record_activity,
    config::{self, NotificationProviderConfig, route_complete},
    domain::{
        DeliveryNotification, NotificationDestinationKind, NotificationDestinations,
        NotificationPriority, UpsertNotificationDestinationInput,
    },
    integrations, notification_policy,
    notification_runtime::{deliver_brrr_notification, store_internal_notification},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use std::{path::PathBuf, sync::Arc};

mod input;
mod snapshot;

type ApiError = (StatusCode, String);

pub(crate) async fn destinations(State(state): State<AppState>) -> Json<NotificationDestinations> {
    Json(snapshot::snapshot(
        &state.config.load(),
        state.config_path.is_some(),
    ))
}

pub(crate) async fn upsert_destination(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(destination): Json<UpsertNotificationDestinationInput>,
) -> Result<Json<NotificationDestinations>, ApiError> {
    input::validate_identity(&id, destination.kind)?;
    let _guard = state.config_write_lock.lock().await;
    let path = writable_path(&state)?;
    let mut next = (*state.config.load_full()).clone();
    if destination.kind == NotificationDestinationKind::Brrr {
        input::apply_brrr(&mut next.notifications.brrr, destination);
    } else {
        input::upsert_provider(&mut next.notifications.providers, &id, destination)?;
    }
    let saved = persist(&state, path, next).await?;
    Ok(Json(snapshot::snapshot(&saved, true)))
}

pub(crate) async fn delete_destination(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<NotificationDestinations>, ApiError> {
    let _guard = state.config_write_lock.lock().await;
    let path = writable_path(&state)?;
    let mut next = (*state.config.load_full()).clone();
    if id.eq_ignore_ascii_case("brrr") {
        next.notifications.brrr.enabled = false;
        next.notifications.brrr.webhook_key.clear();
    } else {
        let before = next.notifications.providers.len();
        next.notifications
            .providers
            .retain(|provider| !provider.id.eq_ignore_ascii_case(&id));
        if next.notifications.providers.len() == before {
            return Err((
                StatusCode::NOT_FOUND,
                "Notification destination not found.".into(),
            ));
        }
    }
    let saved = persist(&state, path, next).await?;
    Ok(Json(snapshot::snapshot(&saved, true)))
}

pub(crate) async fn test_destination(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let config = state.config.load();
    let notification = notification_policy::delivery_notification(
        &config,
        Some("Notification test"),
        "Haven notifications are connected.",
        Some(NotificationPriority::Normal),
        Utc::now(),
    );
    if id.eq_ignore_ascii_case("brrr") {
        return test_brrr(&state, &config.notifications.brrr, &notification).await;
    }
    let provider = config
        .notifications
        .providers
        .iter()
        .find(|provider| provider.id.eq_ignore_ascii_case(&id))
        .cloned()
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                "Notification destination not found.".into(),
            )
        })?;
    test_provider(&state, &provider, &notification).await
}

async fn test_brrr(
    state: &AppState,
    config: &config::BrrrConfig,
    notification: &DeliveryNotification,
) -> Result<StatusCode, ApiError> {
    if !config.enabled || config.webhook_key.trim().is_empty() {
        return Err(unprocessable(
            "Complete and enable this destination before testing it.",
        ));
    }
    store_internal_notification(state, notification).await;
    let result = deliver_brrr_notification(&notification_client()?, config, notification).await;
    match result {
        Ok(_) => {
            record_test_activity(state, "brrr", "brrr", true).await;
            Ok(StatusCode::NO_CONTENT)
        }
        Err(error) => test_failure(state, "brrr", "brrr", error).await,
    }
}

async fn test_provider(
    state: &AppState,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<StatusCode, ApiError> {
    if !route_complete(provider) {
        return Err(unprocessable(
            "Complete this destination before testing it.",
        ));
    }
    store_internal_notification(state, notification).await;
    let domain = integrations::notifications::provider_domain(provider.kind);
    match integrations::notifications::send(&notification_client()?, provider, notification).await {
        Ok(()) => {
            record_test_activity(state, &provider.id, domain, true).await;
            Ok(StatusCode::NO_CONTENT)
        }
        Err(error) => test_failure(state, &provider.id, domain, error.to_string()).await,
    }
}

async fn test_failure(
    state: &AppState,
    destination_id: &str,
    domain: &str,
    error: String,
) -> Result<StatusCode, ApiError> {
    tracing::warn!(
        destination_id,
        error,
        "notification destination test failed"
    );
    record_test_activity(state, destination_id, domain, false).await;
    Err((
        StatusCode::BAD_GATEWAY,
        "The destination could not confirm delivery.".into(),
    ))
}

async fn persist(
    state: &AppState,
    path: PathBuf,
    next: config::Config,
) -> Result<config::Config, ApiError> {
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<config::Config, anyhow::Error>(next)
    })
    .await
    .map_err(internal_error)?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "notification destinations updated");
    Ok(saved)
}

async fn record_test_activity(
    state: &AppState,
    destination_id: &str,
    domain: &str,
    delivered: bool,
) {
    let (title, outcome) = if delivered {
        (
            "Notification test delivered",
            format!("Destination {destination_id} confirmed delivery."),
        )
    } else {
        (
            "Notification test stayed in Haven",
            "External delivery could not be confirmed.".into(),
        )
    };
    record_activity(
        state,
        "notification",
        title.into(),
        format!("Tested the {domain} destination."),
        outcome,
    )
    .await;
}

fn writable_path(state: &AppState) -> Result<PathBuf, ApiError> {
    state.config_path.as_ref().map(|path| path.as_ref().clone()).ok_or_else(|| {
        (StatusCode::CONFLICT, "Haven was started without a config file; create haven.toml before changing notification destinations.".into())
    })
}

fn notification_client() -> Result<reqwest::Client, ApiError> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(internal_error)
}

fn unprocessable(message: &str) -> ApiError {
    (StatusCode::UNPROCESSABLE_ENTITY, message.into())
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
}
