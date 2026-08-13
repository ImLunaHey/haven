use crate::{
    AppState,
    activity_runtime::record_activity,
    automation_conditions::conditions_match,
    device_command::dispatch_capability_command,
    domain::{Automation, AutomationAction, MediaCommand, MediaControlAction, MediaPlaybackState},
    media_api::media_session_command,
    notification_runtime::create_rich_notification,
    scene_engine::{execute_scene, execute_scene_with_restore, restore_scene_point},
    tts_service::speak_on_device,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use futures::future::BoxFuture;
use std::time::Instant;
use uuid::Uuid;

pub(crate) enum AutomationActionError {
    Failed(StatusCode),
    Cancelled,
}

pub(crate) fn action_with_remaining_deadline(
    action: &AutomationAction,
    resume_at: Option<DateTime<Utc>>,
) -> AutomationAction {
    let Some(resume_at) = resume_at else {
        return action.clone();
    };
    let milliseconds = (resume_at - Utc::now()).num_milliseconds().max(0) as u64;
    let seconds = milliseconds.div_ceil(1_000);
    match action {
        AutomationAction::Delay { .. } => AutomationAction::Delay { seconds },
        AutomationAction::WaitUntil { condition, .. } => AutomationAction::WaitUntil {
            condition: condition.clone(),
            timeout_seconds: seconds.max(1),
        },
        _ => action.clone(),
    }
}

pub(crate) async fn execute_action_with_retry(
    state: &AppState,
    automation: &Automation,
    action: &AutomationAction,
    reason: &str,
    run_token: Uuid,
) -> Result<(), AutomationActionError> {
    let attempts = if matches!(
        action,
        AutomationAction::Choose { .. } | AutomationAction::WaitUntil { .. }
    ) {
        0
    } else {
        automation.policy.retry_attempts
    };
    for attempt in 0..=attempts {
        match execute_action_once(state, automation, action, reason, run_token).await {
            Ok(()) => return Ok(()),
            Err(AutomationActionError::Cancelled) => {
                return Err(AutomationActionError::Cancelled);
            }
            Err(error @ AutomationActionError::Failed(_)) if attempt == attempts => {
                return Err(error);
            }
            Err(AutomationActionError::Failed(_)) => {
                cancellable_automation_sleep(
                    state,
                    automation.id,
                    run_token,
                    automation.policy.retry_delay_seconds,
                )
                .await?;
            }
        }
    }
    Ok(())
}

fn execute_action_once<'a>(
    state: &'a AppState,
    automation: &'a Automation,
    action: &'a AutomationAction,
    reason: &'a str,
    run_token: Uuid,
) -> BoxFuture<'a, Result<(), AutomationActionError>> {
    Box::pin(async move {
        let result = match action {
            AutomationAction::SetCapability {
                device_id,
                capability_id,
                value,
            } => execute_set_capability(state, *device_id, *capability_id, value.clone()).await,
            AutomationAction::ActivateScene { scene_id } => {
                execute_scene(state, *scene_id, "An automation activated this scene.").await
            }
            AutomationAction::ActivateSceneWithRestore {
                scene_id,
                restore_key,
            } => execute_scene_with_restore(state, *scene_id, restore_key).await,
            AutomationAction::RestoreScene { restore_key } => {
                restore_scene_point(state, restore_key).await
            }
            AutomationAction::ControlMedia {
                device_name,
                command,
            } => execute_media_action(state, device_name.as_deref(), command).await,
            AutomationAction::SpeakAnnouncement {
                device_id,
                message,
                language,
                slow,
            } => speak_on_device(state, *device_id, message, language.clone(), *slow).await,
            AutomationAction::CreateNotification {
                title,
                message,
                priority,
            } => {
                create_rich_notification(state, title.clone(), message.clone(), *priority).await;
                Ok(())
            }
            AutomationAction::Delay { seconds } => {
                return cancellable_automation_sleep(state, automation.id, run_token, *seconds)
                    .await;
            }
            AutomationAction::WaitUntil {
                condition,
                timeout_seconds,
            } => {
                return wait_until(state, automation.id, run_token, condition, *timeout_seconds)
                    .await;
            }
            AutomationAction::Choose {
                condition,
                then_actions,
                else_actions,
            } => {
                return execute_choice(
                    state,
                    automation,
                    condition,
                    then_actions,
                    else_actions,
                    reason,
                    run_token,
                )
                .await;
            }
            AutomationAction::LogEvent { message } => {
                record_activity(
                    state,
                    "automation",
                    automation.name.clone(),
                    reason.into(),
                    message.clone(),
                )
                .await;
                Ok(())
            }
        };
        result.map_err(AutomationActionError::Failed)
    })
}

async fn execute_set_capability(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: crate::domain::CapabilityValue,
) -> Result<(), StatusCode> {
    dispatch_capability_command(state, device_id, capability_id, value, "automation")
        .await
        .map(|_| ())
}

async fn execute_choice(
    state: &AppState,
    automation: &Automation,
    condition: &crate::domain::AutomationCondition,
    then_actions: &[AutomationAction],
    else_actions: &[AutomationAction],
    reason: &str,
    run_token: Uuid,
) -> Result<(), AutomationActionError> {
    let selected = if conditions_match(state, std::slice::from_ref(condition)).await {
        then_actions
    } else {
        else_actions
    };
    for nested in selected {
        execute_action_with_retry(state, automation, nested, reason, run_token).await?;
    }
    Ok(())
}

async fn execute_media_action(
    state: &AppState,
    device_name: Option<&str>,
    command: &MediaControlAction,
) -> Result<(), StatusCode> {
    let session = state
        .media
        .read()
        .await
        .sessions
        .iter()
        .find(|session| {
            session.supports_remote_control
                && session.state != MediaPlaybackState::Stopped
                && device_name
                    .is_none_or(|expected| expected.eq_ignore_ascii_case(&session.device_name))
        })
        .cloned();
    let Some(session) = session else {
        return Ok(());
    };
    let command = match command {
        MediaControlAction::Pause => MediaCommand::Pause,
        MediaControlAction::Resume => MediaCommand::Resume,
        MediaControlAction::Stop => MediaCommand::Stop,
    };
    media_session_command(State(state.clone()), Path(session.id), Json(command))
        .await
        .map(|_| ())
}

async fn wait_until(
    state: &AppState,
    automation_id: Uuid,
    run_token: Uuid,
    condition: &crate::domain::AutomationCondition,
    timeout_seconds: u64,
) -> Result<(), AutomationActionError> {
    let deadline = Instant::now() + std::time::Duration::from_secs(timeout_seconds);
    loop {
        if conditions_match(state, std::slice::from_ref(condition)).await {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(AutomationActionError::Failed(StatusCode::REQUEST_TIMEOUT));
        }
        cancellable_automation_sleep(state, automation_id, run_token, 1).await?;
    }
}

pub(crate) async fn automation_run_is_current(
    state: &AppState,
    automation_id: Uuid,
    run_token: Uuid,
) -> bool {
    state.automation_run_tokens.lock().await.get(&automation_id) == Some(&run_token)
}

async fn cancellable_automation_sleep(
    state: &AppState,
    automation_id: Uuid,
    run_token: Uuid,
    seconds: u64,
) -> Result<(), AutomationActionError> {
    let deadline = Instant::now() + std::time::Duration::from_secs(seconds);
    loop {
        if !automation_run_is_current(state, automation_id, run_token).await {
            return Err(AutomationActionError::Cancelled);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        tokio::time::sleep(remaining.min(std::time::Duration::from_millis(500))).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AutomationCondition, HouseholdMode};
    use chrono::Duration;

    #[test]
    fn durable_delay_resumes_from_its_original_deadline() {
        let past = Utc::now() - Duration::seconds(5);
        let completed =
            action_with_remaining_deadline(&AutomationAction::Delay { seconds: 30 }, Some(past));
        assert!(matches!(completed, AutomationAction::Delay { seconds: 0 }));

        let waiting = action_with_remaining_deadline(
            &AutomationAction::WaitUntil {
                condition: AutomationCondition::HouseholdMode {
                    mode: HouseholdMode::Away,
                },
                timeout_seconds: 60,
            },
            Some(Utc::now() + Duration::seconds(10)),
        );
        assert!(matches!(
            waiting,
            AutomationAction::WaitUntil {
                timeout_seconds: 9 | 10,
                ..
            }
        ));
    }
}
