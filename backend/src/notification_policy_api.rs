use crate::{
    AppState,
    config::{self, NotificationPolicyConfig},
    domain::{NotificationPolicySettings, UpdateNotificationPolicyInput},
};
use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;

type ApiError = (StatusCode, String);

pub(crate) async fn policy(State(state): State<AppState>) -> Json<NotificationPolicySettings> {
    Json(snapshot(&state.config.load(), state.config_path.is_some()))
}

pub(crate) async fn update_policy(
    State(state): State<AppState>,
    Json(input): Json<UpdateNotificationPolicyInput>,
) -> Result<Json<NotificationPolicySettings>, ApiError> {
    let _guard = state.config_write_lock.lock().await;
    let path = state.config_path.as_ref().cloned().ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing notification behavior."
                .into(),
        )
    })?;
    let mut next = (*state.config.load_full()).clone();
    next.notifications.policy = Some(NotificationPolicyConfig {
        title: input.title.trim().to_owned(),
        default_priority: input.default_priority,
        quiet_hours_priority: input.quiet_hours_priority,
        critical_keywords: normalize_keywords(input.critical_keywords),
        high_priority_keywords: normalize_keywords(input.high_priority_keywords),
        sound: input.sound.trim().to_owned(),
        critical_volume: input.critical_volume,
        max_attempts: input.max_attempts,
        retry_seconds: input.retry_seconds,
        expiration_minutes: input.expiration_minutes,
    });
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<config::Config, anyhow::Error>(next)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "notification behavior updated");
    Ok(Json(snapshot(&saved, true)))
}

fn snapshot(config: &config::Config, config_writable: bool) -> NotificationPolicySettings {
    let policy = config.notifications.effective_policy();
    NotificationPolicySettings {
        config_writable,
        title: policy.title,
        default_priority: policy.default_priority,
        quiet_hours_priority: policy.quiet_hours_priority,
        critical_keywords: policy.critical_keywords,
        high_priority_keywords: policy.high_priority_keywords,
        sound: policy.sound,
        critical_volume: policy.critical_volume,
        max_attempts: policy.max_attempts,
        retry_seconds: policy.retry_seconds,
        expiration_minutes: policy.expiration_minutes,
    }
}

fn normalize_keywords(keywords: Vec<String>) -> Vec<String> {
    keywords
        .into_iter()
        .map(|keyword| keyword.trim().to_owned())
        .filter(|keyword| !keyword.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NotificationPriority;

    #[test]
    fn legacy_brrr_behavior_migrates_into_the_shared_policy_snapshot() {
        let mut config = config::Config::default();
        config.notifications.brrr.title = "Apartment".into();
        config.notifications.brrr.interruption_level = "time-sensitive".into();
        let settings = snapshot(&config, true);
        assert_eq!(settings.title, "Apartment");
        assert_eq!(settings.default_priority, NotificationPriority::High);
    }

    #[test]
    fn explicit_shared_policy_takes_precedence_over_legacy_values() {
        let mut config = config::Config::default();
        config.notifications.brrr.title = "Legacy".into();
        config.notifications.policy = Some(NotificationPolicyConfig {
            title: "Haven".into(),
            ..NotificationPolicyConfig::default()
        });
        assert_eq!(snapshot(&config, true).title, "Haven");
    }
}
