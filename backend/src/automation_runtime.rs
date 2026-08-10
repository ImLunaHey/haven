use crate::automation_actions::{
    AutomationActionError, action_with_remaining_deadline, automation_run_is_current,
    execute_action_with_retry,
};
use crate::automation_runs::{
    persist_platform_now, record_run, record_run_started, remove_pending_automation,
    upsert_pending_automation,
};
use crate::{activity_runtime::record_activity, *};
use std::time::Instant;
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
    let run_lock = automation_run_lock(s, a.id).await;
    if !admit_automation_run(s, a, run_token, trigger).await {
        return;
    }
    let pending = pending_execution(a, run_token, trigger, reason);
    checkpoint_new_run(s, &pending).await;

    let _run_guard = run_lock.lock().await;
    if !activate_locked_run(s, &pending).await {
        return;
    }
    execute_automation_run(s, pending, run_token).await;
    clear_active_run(s, a.id, run_token).await;
}

async fn automation_run_lock(state: &AppState, automation_id: Uuid) -> Arc<Mutex<()>> {
    let mut locks = state.automation_run_locks.lock().await;
    locks
        .entry(automation_id)
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

async fn admit_automation_run(
    state: &AppState,
    automation: &Automation,
    run_token: Uuid,
    trigger: &str,
) -> bool {
    match automation.policy.execution_mode {
        AutomationExecutionMode::Single => {
            let mut active = state.automation_run_tokens.lock().await;
            if active.contains_key(&automation.id) {
                drop(active);
                record_run(
                    state,
                    automation,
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
                return false;
            }
            active.insert(automation.id, run_token);
        }
        AutomationExecutionMode::Restart => {
            state
                .automation_run_tokens
                .lock()
                .await
                .insert(automation.id, run_token);
        }
        AutomationExecutionMode::Queued => {}
    }
    true
}

fn pending_execution(
    automation: &Automation,
    run_token: Uuid,
    trigger: &str,
    reason: &str,
) -> storage::PendingAutomationExecution {
    storage::PendingAutomationExecution {
        id: run_token,
        automation: automation.clone(),
        trigger: trigger.into(),
        reason: reason.into(),
        started_at: Utc::now(),
        next_action_index: 0,
        resume_at: None,
        actions_executed: 0,
        errors: Vec::new(),
    }
}

async fn checkpoint_new_run(state: &AppState, pending: &storage::PendingAutomationExecution) {
    upsert_pending_automation(state, pending.clone()).await;
    record_run_started(
        state,
        pending,
        if pending.automation.policy.execution_mode == AutomationExecutionMode::Queued {
            "queued"
        } else {
            "running"
        },
    )
    .await;
    persist_platform_now(state).await;
}

async fn activate_locked_run(
    state: &AppState,
    pending: &storage::PendingAutomationExecution,
) -> bool {
    let automation = &pending.automation;
    if automation.policy.execution_mode == AutomationExecutionMode::Queued {
        state
            .automation_run_tokens
            .lock()
            .await
            .insert(automation.id, pending.id);
        record_run_started(state, pending, "running").await;
    } else if !automation_run_is_current(state, automation.id, pending.id).await {
        record_run(
            state,
            automation,
            AutomationRunCompletion {
                id: pending.id,
                trigger: pending.trigger.clone(),
                started_at: pending.started_at,
                actions_executed: 0,
                errors: vec!["a newer run replaced this one".into()],
                status_override: Some("cancelled"),
            },
        )
        .await;
        remove_pending_automation(state, pending.id).await;
        persist_platform_now(state).await;
        return false;
    }
    true
}

async fn clear_active_run(state: &AppState, automation_id: Uuid, run_token: Uuid) {
    let mut active = state.automation_run_tokens.lock().await;
    if active.get(&automation_id) == Some(&run_token) {
        active.remove(&automation_id);
    }
}

pub(crate) async fn execute_automation_run(
    state: &AppState,
    mut pending: storage::PendingAutomationExecution,
    run_token: Uuid,
) {
    let automation = pending.automation.clone();
    let deadline = automation_deadline(&pending);
    if let Some(current) = state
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
        status_override =
            execute_next_action(state, &automation, &mut pending, run_token, deadline).await;
        if status_override.is_some() {
            break;
        }
    }
    complete_automation_run(state, automation, pending, status_override).await;
}

fn automation_deadline(pending: &storage::PendingAutomationExecution) -> Instant {
    let elapsed_seconds = (Utc::now() - pending.started_at).num_seconds().max(0) as u64;
    let remaining = pending
        .automation
        .policy
        .max_runtime_seconds
        .saturating_sub(elapsed_seconds);
    Instant::now() + std::time::Duration::from_secs(remaining)
}

async fn execute_next_action(
    state: &AppState,
    automation: &Automation,
    pending: &mut storage::PendingAutomationExecution,
    run_token: Uuid,
    deadline: Instant,
) -> Option<&'static str> {
    if !automation_run_is_current(state, automation.id, run_token).await {
        pending.errors.push("a newer run replaced this one".into());
        return Some("cancelled");
    }
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        pending.errors.push("maximum runtime expired".into());
        return Some("timed_out");
    }
    let index = pending.next_action_index;
    let action = automation.actions[index].clone();
    checkpoint_action_deadline(state, pending, &action).await;
    let effective_action = action_with_remaining_deadline(&action, pending.resume_at);
    let result = tokio::time::timeout(
        remaining,
        execute_action_with_retry(
            state,
            automation,
            &effective_action,
            &pending.reason,
            run_token,
        ),
    )
    .await;
    let status = apply_action_result(pending, index, result);
    upsert_pending_automation(state, pending.clone()).await;
    persist_platform_now(state).await;
    status
}

async fn checkpoint_action_deadline(
    state: &AppState,
    pending: &mut storage::PendingAutomationExecution,
    action: &AutomationAction,
) {
    if pending.resume_at.is_some() {
        return;
    }
    pending.resume_at = match action {
        AutomationAction::Delay { seconds } => {
            Some(Utc::now() + Duration::seconds(*seconds as i64))
        }
        AutomationAction::WaitUntil {
            timeout_seconds, ..
        } => Some(Utc::now() + Duration::seconds(*timeout_seconds as i64)),
        _ => None,
    };
    upsert_pending_automation(state, pending.clone()).await;
    persist_platform_now(state).await;
}

fn apply_action_result(
    pending: &mut storage::PendingAutomationExecution,
    index: usize,
    result: Result<Result<(), AutomationActionError>, tokio::time::error::Elapsed>,
) -> Option<&'static str> {
    match result {
        Ok(Ok(())) => {
            pending.actions_executed += 1;
            pending.next_action_index += 1;
            pending.resume_at = None;
            None
        }
        Ok(Err(AutomationActionError::Cancelled)) => {
            pending.errors.push("a newer run replaced this one".into());
            Some("cancelled")
        }
        Ok(Err(AutomationActionError::Failed(status))) => {
            pending
                .errors
                .push(format!("action {} failed with {status}", index + 1));
            pending.next_action_index += 1;
            pending.resume_at = None;
            None
        }
        Err(_) => {
            pending
                .errors
                .push(format!("action {} exceeded the maximum runtime", index + 1));
            Some("timed_out")
        }
    }
}

async fn complete_automation_run(
    state: &AppState,
    automation: Automation,
    pending: storage::PendingAutomationExecution,
    status_override: Option<&'static str>,
) {
    let _ = state.tx.send(RealtimeEvent::AutomationTriggered {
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
        state,
        "automation",
        format!("{} ran", automation.name),
        pending.reason.clone(),
        outcome,
    )
    .await;
    record_run(
        state,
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
    remove_pending_automation(state, pending.id).await;
    persist_platform_now(state).await;
}
