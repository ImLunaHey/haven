use crate::automation_actions::{
    AutomationActionError, action_with_remaining_deadline, automation_run_is_current,
    execute_action_with_retry,
};
use crate::backup_api::platform_snapshot;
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
