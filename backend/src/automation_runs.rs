use crate::{
    AppState, AutomationRunCompletion,
    backup_api::platform_snapshot,
    domain::{Automation, AutomationRun, RealtimeEvent},
    storage,
};
use chrono::Utc;
use uuid::Uuid;

pub(crate) async fn record_run(
    state: &AppState,
    automation: &Automation,
    completion: AutomationRunCompletion,
) {
    let run = completed_run(automation, completion);
    let run_id = run.id;
    let status = run.status.clone();
    upsert_run(state, run).await;
    let _ = state.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: automation.id,
        run_id,
        status,
    });
}

fn completed_run(automation: &Automation, completion: AutomationRunCompletion) -> AutomationRun {
    let status = if let Some(status) = completion.status_override {
        status.into()
    } else if completion.errors.is_empty() {
        "succeeded".into()
    } else if completion.actions_executed > 0 {
        "partially_succeeded".into()
    } else {
        "failed".into()
    };
    AutomationRun {
        id: completion.id,
        automation_id: automation.id,
        status,
        trigger: completion.trigger,
        started_at: completion.started_at,
        finished_at: Utc::now(),
        actions_executed: completion.actions_executed,
        error: (!completion.errors.is_empty()).then(|| completion.errors.join("; ")),
    }
}

pub(crate) async fn record_run_started(
    state: &AppState,
    pending: &storage::PendingAutomationExecution,
    status: &str,
) {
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
    upsert_run(state, run).await;
    let _ = state.tx.send(RealtimeEvent::AutomationRunChanged {
        automation_id: pending.automation.id,
        run_id: pending.id,
        status: status.into(),
    });
}

async fn upsert_run(state: &AppState, run: AutomationRun) {
    let mut runs = state.runs.write().await;
    if let Some(current) = runs.iter_mut().find(|current| current.id == run.id) {
        *current = run;
        return;
    }
    if runs.len() >= 500 {
        runs.pop_back();
    }
    runs.push_front(run);
}

pub(crate) async fn upsert_pending_automation(
    state: &AppState,
    pending: storage::PendingAutomationExecution,
) {
    let mut executions = state.pending_automations.write().await;
    if let Some(current) = executions
        .iter_mut()
        .find(|current| current.id == pending.id)
    {
        *current = pending;
    } else {
        executions.push_back(pending);
    }
}

pub(crate) async fn remove_pending_automation(state: &AppState, run_id: Uuid) {
    state
        .pending_automations
        .write()
        .await
        .retain(|execution| execution.id != run_id);
}

pub(crate) async fn persist_platform_now(state: &AppState) {
    let Some(pool) = &state.pool else {
        return;
    };
    let snapshot = platform_snapshot(state).await;
    if let Err(error) = storage::save(pool, &snapshot).await {
        tracing::warn!(%error, "automation checkpoint failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completed_run_reports_partial_success() {
        let automation = crate::seed::seed().2.remove(0);
        let run = completed_run(
            &automation,
            AutomationRunCompletion {
                id: Uuid::nil(),
                trigger: "manual".into(),
                started_at: Utc::now(),
                actions_executed: 1,
                errors: vec!["second action failed".into()],
                status_override: None,
            },
        );

        assert_eq!(run.status, "partially_succeeded");
        assert_eq!(run.error.as_deref(), Some("second action failed"));
    }
}
