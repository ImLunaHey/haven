use crate::{
    AppState, AutomationRunCompletion,
    automation_runs::{
        persist_platform_now, record_run, record_run_started, remove_pending_automation,
    },
    automation_runtime::execute_automation_run,
    domain::AutomationExecutionMode,
    storage,
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

pub(crate) async fn resume_pending_automations(state: AppState) {
    let mut grouped = HashMap::<Uuid, Vec<storage::PendingAutomationExecution>>::new();
    for execution in state.pending_automations.read().await.iter().cloned() {
        grouped
            .entry(execution.automation.id)
            .or_default()
            .push(execution);
    }
    for mut executions in grouped.into_values() {
        executions.sort_by_key(|execution| execution.started_at);
        resume_group(&state, executions).await;
    }
    persist_platform_now(&state).await;
}

async fn resume_group(state: &AppState, mut executions: Vec<storage::PendingAutomationExecution>) {
    let mode = executions
        .last()
        .map(|execution| execution.automation.policy.execution_mode.clone());
    match mode {
        Some(AutomationExecutionMode::Queued) => spawn_queued(state, executions),
        Some(AutomationExecutionMode::Restart) => {
            if let Some(latest) = executions.pop() {
                cancel_superseded(
                    state,
                    executions,
                    "a newer run replaced this one during restart",
                    "cancelled",
                )
                .await;
                spawn_resume(state, latest);
            }
        }
        Some(AutomationExecutionMode::Single) => {
            if let Some(first) = executions.first().cloned() {
                cancel_superseded(
                    state,
                    executions.into_iter().skip(1),
                    "another run was already active during restart",
                    "skipped",
                )
                .await;
                spawn_resume(state, first);
            }
        }
        None => {}
    }
}

fn spawn_queued(state: &AppState, executions: Vec<storage::PendingAutomationExecution>) {
    let state = state.clone();
    tokio::spawn(async move {
        for execution in executions {
            resume_pending_automation(&state, execution).await;
        }
    });
}

fn spawn_resume(state: &AppState, execution: storage::PendingAutomationExecution) {
    let state = state.clone();
    tokio::spawn(async move {
        resume_pending_automation(&state, execution).await;
    });
}

async fn cancel_superseded(
    state: &AppState,
    executions: impl IntoIterator<Item = storage::PendingAutomationExecution>,
    reason: &str,
    status: &'static str,
) {
    for execution in executions {
        record_run(
            state,
            &execution.automation,
            AutomationRunCompletion {
                id: execution.id,
                trigger: execution.trigger,
                started_at: execution.started_at,
                actions_executed: execution.actions_executed,
                errors: vec![reason.into()],
                status_override: Some(status),
            },
        )
        .await;
        remove_pending_automation(state, execution.id).await;
    }
}

async fn resume_pending_automation(state: &AppState, pending: storage::PendingAutomationExecution) {
    let automation_id = pending.automation.id;
    let run_token = pending.id;
    let run_lock = {
        let mut locks = state.automation_run_locks.lock().await;
        locks
            .entry(automation_id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    };
    let _run_guard = run_lock.lock().await;
    state
        .automation_run_tokens
        .lock()
        .await
        .insert(automation_id, run_token);
    record_run_started(state, &pending, "running").await;
    execute_automation_run(state, pending, run_token).await;
    let mut active = state.automation_run_tokens.lock().await;
    if active.get(&automation_id) == Some(&run_token) {
        active.remove(&automation_id);
    }
}
