use crate::backup_api::platform_snapshot;
use crate::notification_runtime::deliver_external_notification;
use crate::{activity_runtime::record_activity, *};
use std::time::Instant;

async fn execute_media_automation_action(
    s: &AppState,
    device_name: Option<&str>,
    command: &MediaControlAction,
) -> Result<(), StatusCode> {
    let session = s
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
    media_session_command(State(s.clone()), Path(session.id), Json(command))
        .await
        .map(|_| ())
}
pub(crate) async fn run_automation(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let a = s
        .automations
        .read()
        .await
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !conditions_match(&s, &a.conditions).await {
        return Err(StatusCode::CONFLICT);
    }
    tokio::spawn(async move {
        dispatch_automation(&s, &a, "manual", "You asked Haven to run it now.").await;
    });
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn dispatch_automation(s: &AppState, a: &Automation, trigger: &str, reason: &str) {
    let run_token = Uuid::new_v4();
    let run_lock = {
        let mut locks = s.automation_run_locks.lock().await;
        locks
            .entry(a.id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    };
    match a.policy.execution_mode {
        AutomationExecutionMode::Single => {
            let mut active = s.automation_run_tokens.lock().await;
            if active.contains_key(&a.id) {
                drop(active);
                record_run(
                    s,
                    a,
                    AutomationRunCompletion {
                        id: Uuid::new_v4(),
                        trigger: trigger.into(),
                        started_at: Utc::now(),
                        actions_executed: 0,
                        errors: vec!["another run is already active".into()],
                        status_override: Some("skipped"),
                    },
                )
                .await;
                return;
            }
            active.insert(a.id, run_token);
        }
        AutomationExecutionMode::Restart => {
            s.automation_run_tokens.lock().await.insert(a.id, run_token);
        }
        AutomationExecutionMode::Queued => {}
    }

    let pending = storage::PendingAutomationExecution {
        id: run_token,
        automation: a.clone(),
        trigger: trigger.into(),
        reason: reason.into(),
        started_at: Utc::now(),
        next_action_index: 0,
        resume_at: None,
        actions_executed: 0,
        errors: Vec::new(),
    };
    upsert_pending_automation(s, pending.clone()).await;
    record_run_started(
        s,
        &pending,
        if a.policy.execution_mode == AutomationExecutionMode::Queued {
            "queued"
        } else {
            "running"
        },
    )
    .await;
    persist_platform_now(s).await;

    let _run_guard = run_lock.lock().await;
    if a.policy.execution_mode == AutomationExecutionMode::Queued {
        s.automation_run_tokens.lock().await.insert(a.id, run_token);
        record_run_started(s, &pending, "running").await;
    } else if !automation_run_is_current(s, a.id, run_token).await {
        record_run(
            s,
            a,
            AutomationRunCompletion {
                id: run_token,
                trigger: trigger.into(),
                started_at: Utc::now(),
                actions_executed: 0,
                errors: vec!["a newer run replaced this one".into()],
                status_override: Some("cancelled"),
            },
        )
        .await;
        remove_pending_automation(s, run_token).await;
        persist_platform_now(s).await;
        return;
    }

    execute_automation_run(s, pending, run_token).await;
    let mut active = s.automation_run_tokens.lock().await;
    if active.get(&a.id) == Some(&run_token) {
        active.remove(&a.id);
    }
}

async fn execute_automation_run(
    s: &AppState,
    mut pending: storage::PendingAutomationExecution,
    run_token: Uuid,
) {
    let automation = pending.automation.clone();
    let elapsed_seconds = (Utc::now() - pending.started_at).num_seconds().max(0) as u64;
    let remaining_runtime = automation
        .policy
        .max_runtime_seconds
        .saturating_sub(elapsed_seconds);
    let deadline = Instant::now() + std::time::Duration::from_secs(remaining_runtime);
    if let Some(current) = s
        .automations
        .write()
        .await
        .iter_mut()
        .find(|current| current.id == automation.id)
    {
        current.last_run = Some(pending.started_at);
    }
    let mut status_override = None;
    while pending.next_action_index < automation.actions.len() {
        let index = pending.next_action_index;
        if !automation_run_is_current(s, automation.id, run_token).await {
            pending.errors.push("a newer run replaced this one".into());
            status_override = Some("cancelled");
            break;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            pending.errors.push("maximum runtime expired".into());
            status_override = Some("timed_out");
            break;
        }
        let action = automation.actions[index].clone();
        if pending.resume_at.is_none() {
            pending.resume_at = match &action {
                AutomationAction::Delay { seconds } => {
                    Some(Utc::now() + Duration::seconds(*seconds as i64))
                }
                AutomationAction::WaitUntil {
                    timeout_seconds, ..
                } => Some(Utc::now() + Duration::seconds(*timeout_seconds as i64)),
                _ => None,
            };
            upsert_pending_automation(s, pending.clone()).await;
            persist_platform_now(s).await;
        }
        let effective_action = action_with_remaining_deadline(&action, pending.resume_at);
        let result = tokio::time::timeout(
            remaining,
            execute_action_with_retry(
                s,
                &automation,
                &effective_action,
                &pending.reason,
                run_token,
            ),
        )
        .await;
        match result {
            Ok(Ok(())) => {
                pending.actions_executed += 1;
                pending.next_action_index += 1;
                pending.resume_at = None;
            }
            Ok(Err(AutomationActionError::Cancelled)) => {
                pending.errors.push("a newer run replaced this one".into());
                status_override = Some("cancelled");
            }
            Ok(Err(AutomationActionError::Failed(status))) => {
                pending
                    .errors
                    .push(format!("action {} failed with {status}", index + 1));
                pending.next_action_index += 1;
                pending.resume_at = None;
            }
            Err(_) => {
                pending
                    .errors
                    .push(format!("action {} exceeded the maximum runtime", index + 1));
                status_override = Some("timed_out");
            }
        }
        upsert_pending_automation(s, pending.clone()).await;
        persist_platform_now(s).await;
        if status_override.is_some() {
            break;
        }
    }
    let _ = s.tx.send(RealtimeEvent::AutomationTriggered {
        automation_id: automation.id,
        name: automation.name.clone(),
    });
    let outcome = if pending.errors.is_empty() {
        format!(
            "Haven completed {} configured actions.",
            pending.actions_executed
        )
    } else {
        format!(
            "Haven completed {} actions; {} failed safely.",
            pending.actions_executed,
            pending.errors.len()
        )
    };
    record_activity(
        s,
        "automation",
        format!("{} ran", automation.name),
        pending.reason.clone(),
        outcome,
    )
    .await;
    record_run(
        s,
        &automation,
        AutomationRunCompletion {
            id: pending.id,
            trigger: pending.trigger.clone(),
            started_at: pending.started_at,
            actions_executed: pending.actions_executed,
            errors: pending.errors,
            status_override,
        },
    )
    .await;
    remove_pending_automation(s, pending.id).await;
    persist_platform_now(s).await;
}

fn action_with_remaining_deadline(
    action: &AutomationAction,
    resume_at: Option<chrono::DateTime<Utc>>,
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

enum AutomationActionError {
    Failed(StatusCode),
    Cancelled,
}

async fn execute_action_with_retry(
    s: &AppState,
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
        match execute_action_once(s, automation, action, reason, run_token).await {
            Ok(()) => return Ok(()),
            Err(AutomationActionError::Cancelled) => {
                return Err(AutomationActionError::Cancelled);
            }
            Err(error @ AutomationActionError::Failed(_)) if attempt == attempts => {
                return Err(error);
            }
            Err(AutomationActionError::Failed(_)) => {
                cancellable_automation_sleep(
                    s,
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
    s: &'a AppState,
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
            } => dispatch_capability_command(
                s,
                *device_id,
                *capability_id,
                value.clone(),
                "automation",
            )
            .await
            .map(|_| ()),
            AutomationAction::ActivateScene { scene_id } => {
                execute_scene(s, *scene_id, "An automation activated this scene.").await
            }
            AutomationAction::ActivateSceneWithRestore {
                scene_id,
                restore_key,
            } => execute_scene_with_restore(s, *scene_id, restore_key).await,
            AutomationAction::RestoreScene { restore_key } => {
                restore_scene_point(s, restore_key).await
            }
            AutomationAction::ControlMedia {
                device_name,
                command,
            } => execute_media_automation_action(s, device_name.as_deref(), command).await,
            AutomationAction::CreateNotification { message } => {
                create_notification(s, message.clone()).await;
                Ok(())
            }
            AutomationAction::Delay { seconds } => {
                return cancellable_automation_sleep(s, automation.id, run_token, *seconds).await;
            }
            AutomationAction::WaitUntil {
                condition,
                timeout_seconds,
            } => {
                let deadline = Instant::now() + std::time::Duration::from_secs(*timeout_seconds);
                loop {
                    if conditions_match(s, std::slice::from_ref(condition)).await {
                        return Ok(());
                    }
                    if Instant::now() >= deadline {
                        return Err(AutomationActionError::Failed(StatusCode::REQUEST_TIMEOUT));
                    }
                    cancellable_automation_sleep(s, automation.id, run_token, 1).await?;
                }
            }
            AutomationAction::Choose {
                condition,
                then_actions,
                else_actions,
            } => {
                let selected = if conditions_match(s, std::slice::from_ref(condition)).await {
                    then_actions
                } else {
                    else_actions
                };
                for nested in selected {
                    execute_action_with_retry(s, automation, nested, reason, run_token).await?;
                }
                return Ok(());
            }
            AutomationAction::LogEvent { message } => {
                record_activity(
                    s,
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

async fn automation_run_is_current(s: &AppState, automation_id: Uuid, run_token: Uuid) -> bool {
    s.automation_run_tokens.lock().await.get(&automation_id) == Some(&run_token)
}

async fn cancellable_automation_sleep(
    s: &AppState,
    automation_id: Uuid,
    run_token: Uuid,
    seconds: u64,
) -> Result<(), AutomationActionError> {
    let deadline = Instant::now() + std::time::Duration::from_secs(seconds);
    loop {
        if !automation_run_is_current(s, automation_id, run_token).await {
            return Err(AutomationActionError::Cancelled);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        tokio::time::sleep(remaining.min(std::time::Duration::from_millis(500))).await;
    }
}
async fn record_run(s: &AppState, a: &Automation, completion: AutomationRunCompletion) {
    let run = AutomationRun {
        id: completion.id,
        automation_id: a.id,
        status: if let Some(status) = completion.status_override {
            status.into()
        } else if completion.errors.is_empty() {
            "succeeded".into()
        } else if completion.actions_executed > 0 {
            "partially_succeeded".into()
        } else {
            "failed".into()
        },
        trigger: completion.trigger,
        started_at: completion.started_at,
        finished_at: Utc::now(),
        actions_executed: completion.actions_executed,
        error: (!completion.errors.is_empty()).then(|| completion.errors.join("; ")),
    };
    let status = run.status.clone();
    let mut runs = s.runs.write().await;
    if let Some(current) = runs.iter_mut().find(|current| current.id == completion.id) {
        *current = run;
    } else {
        if runs.len() >= 500 {
            runs.pop_back();
        }
        runs.push_front(run);
    }
    drop(runs);
    let _ = s.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: a.id,
        run_id: completion.id,
        status,
    });
}

async fn record_run_started(
    s: &AppState,
    pending: &storage::PendingAutomationExecution,
    status: &str,
) {
    let mut runs = s.runs.write().await;
    let run = AutomationRun {
        id: pending.id,
        automation_id: pending.automation.id,
        status: status.into(),
        trigger: pending.trigger.clone(),
        started_at: pending.started_at,
        finished_at: Utc::now(),
        actions_executed: pending.actions_executed,
        error: None,
    };
    if let Some(current) = runs.iter_mut().find(|current| current.id == pending.id) {
        *current = run;
    } else {
        if runs.len() >= 500 {
            runs.pop_back();
        }
        runs.push_front(run);
    }
    drop(runs);
    let _ = s.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: pending.automation.id,
        run_id: pending.id,
        status: status.into(),
    });
}

async fn upsert_pending_automation(s: &AppState, pending: storage::PendingAutomationExecution) {
    let mut executions = s.pending_automations.write().await;
    if let Some(current) = executions
        .iter_mut()
        .find(|current| current.id == pending.id)
    {
        *current = pending;
    } else {
        executions.push_back(pending);
    }
}

async fn remove_pending_automation(s: &AppState, run_id: Uuid) {
    s.pending_automations
        .write()
        .await
        .retain(|execution| execution.id != run_id);
}

pub(crate) async fn persist_platform_now(s: &AppState) {
    let Some(pool) = &s.pool else {
        return;
    };
    let snapshot = platform_snapshot(s).await;
    if let Err(error) = storage::save(pool, &snapshot).await {
        tracing::warn!(%error, "automation checkpoint failed");
    }
}

pub(crate) async fn resume_pending_automations(s: AppState) {
    let mut grouped = HashMap::<Uuid, Vec<storage::PendingAutomationExecution>>::new();
    for execution in s.pending_automations.read().await.iter().cloned() {
        grouped
            .entry(execution.automation.id)
            .or_default()
            .push(execution);
    }
    for mut executions in grouped.into_values() {
        executions.sort_by_key(|execution| execution.started_at);
        let mode = executions
            .last()
            .map(|execution| execution.automation.policy.execution_mode.clone());
        match mode {
            Some(AutomationExecutionMode::Queued) => {
                let state = s.clone();
                tokio::spawn(async move {
                    for execution in executions {
                        resume_pending_automation(&state, execution).await;
                    }
                });
            }
            Some(AutomationExecutionMode::Restart) => {
                if let Some(latest) = executions.pop() {
                    for superseded in executions {
                        record_run(
                            &s,
                            &superseded.automation,
                            AutomationRunCompletion {
                                id: superseded.id,
                                trigger: superseded.trigger,
                                started_at: superseded.started_at,
                                actions_executed: superseded.actions_executed,
                                errors: vec!["a newer run replaced this one during restart".into()],
                                status_override: Some("cancelled"),
                            },
                        )
                        .await;
                        remove_pending_automation(&s, superseded.id).await;
                    }
                    let state = s.clone();
                    tokio::spawn(async move {
                        resume_pending_automation(&state, latest).await;
                    });
                }
            }
            Some(AutomationExecutionMode::Single) => {
                if let Some(first) = executions.first().cloned() {
                    for duplicate in executions.into_iter().skip(1) {
                        record_run(
                            &s,
                            &duplicate.automation,
                            AutomationRunCompletion {
                                id: duplicate.id,
                                trigger: duplicate.trigger,
                                started_at: duplicate.started_at,
                                actions_executed: duplicate.actions_executed,
                                errors: vec![
                                    "another run was already active during restart".into(),
                                ],
                                status_override: Some("skipped"),
                            },
                        )
                        .await;
                        remove_pending_automation(&s, duplicate.id).await;
                    }
                    let state = s.clone();
                    tokio::spawn(async move {
                        resume_pending_automation(&state, first).await;
                    });
                }
            }
            None => {}
        }
    }
    persist_platform_now(&s).await;
}

async fn resume_pending_automation(s: &AppState, pending: storage::PendingAutomationExecution) {
    let automation_id = pending.automation.id;
    let run_token = pending.id;
    let run_lock = {
        let mut locks = s.automation_run_locks.lock().await;
        locks
            .entry(automation_id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    };
    let _run_guard = run_lock.lock().await;
    s.automation_run_tokens
        .lock()
        .await
        .insert(automation_id, run_token);
    record_run_started(s, &pending, "running").await;
    execute_automation_run(s, pending, run_token).await;
    let mut active = s.automation_run_tokens.lock().await;
    if active.get(&automation_id) == Some(&run_token) {
        active.remove(&automation_id);
    }
}
pub(crate) async fn create_notification(s: &AppState, message: String) {
    store_internal_notification(s, &message).await;
    let state = s.clone();
    tokio::spawn(async move {
        let _ = deliver_external_notification(&state, &message).await;
    });
}

pub(crate) async fn store_internal_notification(s: &AppState, message: &str) {
    let item = Notification {
        id: Uuid::new_v4(),
        message: message.into(),
        read: false,
        created_at: Utc::now(),
    };
    let id = item.id;
    let timestamp = item.created_at;
    let mut items = s.notifications.write().await;
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(item);
    drop(items);
    let _ = s.tx.send(RealtimeEvent::AlertCreated {
        id,
        message: message.into(),
        timestamp,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
