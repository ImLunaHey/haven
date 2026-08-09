import { useState } from "react";
import {
  Check,
  Clock3,
  History as HistoryIcon,
  LoaderCircle,
  Pencil,
  Plus,
  Trash2,
  Workflow,
  XCircle,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AppData } from "../appTypes";
import type { Automation } from "../types";
import AutomationEditor from "../components/AutomationEditor";
import AutomationToggle from "../components/AutomationToggle";
import Page from "../components/Page";
import ScheduleList from "../components/ScheduleList";
import { useAutomationRunsQuery } from "../queries/useAutomationRunsQuery";
import { useDeleteAutomation } from "../queries/useDeleteAutomation";
import { useRunAutomation } from "../queries/useRunAutomation";
import { useSchedulesQuery } from "../queries/useSchedulesQuery";
import { useUpdateAutomation } from "../queries/useUpdateAutomation";
import AutomationPacks from "../components/AutomationPacks";

function describeTrigger(automation: Automation) {
  const description = (() => {
    switch (automation.trigger.type) {
    case "numeric_above":
      return `a value rises above ${automation.trigger.value}`;
    case "numeric_below":
      return `a value falls below ${automation.trigger.value}`;
    case "boolean_became_true":
      return "something becomes active";
    case "boolean_became_false":
      return "something becomes inactive";
    case "capability_changed":
      return "a value changes";
    case "event_received":
      return automation.trigger.value
        ? `the “${automation.trigger.value}” event is received`
        : "a device event is received";
    case "time":
      return `it is ${automation.trigger.time}`;
    case "household_mode_changed":
      return `the household becomes ${automation.trigger.mode}`;
    case "camera_event": {
      const subject = automation.trigger.detection?.replaceAll("_", " ") ?? automation.trigger.kind?.replaceAll("_", " ") ?? "activity";
      return `a camera reports ${subject}`;
    }
    case "media_playback":
      return `${automation.trigger.device_name ?? "Jellyfin"} becomes ${automation.trigger.state}`;
    case "manual":
      return "you run it";
    }
  })();
  return automation.policy.for_seconds > 0
    ? `${description} for ${automation.policy.for_seconds} seconds`
    : description;
}

export default function AutomationsPage({
  data,
}: {
  data: AppData;
  reload: () => Promise<void>;
}) {
  const { t } = useTranslation();
  const { data: schedules = [], isLoading: schedulesLoading } = useSchedulesQuery();
  const [editor, setEditor] = useState<{ open: boolean; automation?: Automation }>({
    open: false,
  });
  const [expanded, setExpanded] = useState<string>();
  const { data: runs = [], isLoading: runsLoading } =
    useAutomationRunsQuery(expanded);
  const update = useUpdateAutomation();
  const remove = useDeleteAutomation();
  const run = useRunAutomation();

  const toggle = (automation: Automation) =>
    update.mutate({
      id: automation.id,
      input: {
        name: automation.name,
        enabled: !automation.enabled,
        trigger: automation.trigger,
        conditions: automation.conditions ?? [],
        actions: automation.actions,
        cooldown_seconds: automation.cooldown_seconds,
        policy: automation.policy,
      },
    });

  return (
    <Page title={t("automation.title")} sub={t("automation.subtitle")}>
      <div className="page-actions">
        <button
          className="primary"
          onClick={() => setEditor({ open: !editor.open })}
        >
          <Plus /> {t("automation.new")}
        </button>
      </div>
      {editor.open && (
        <AutomationEditor
          key={editor.automation?.id ?? "new"}
          data={data}
          automation={editor.automation}
          onClose={() => setEditor({ open: false })}
        />
      )}
      <AutomationPacks />
      <section className="panel schedule-panel">
        <div className="schedule-heading">
          <div>
            <h2>Configuration routines</h2>
            <p>Read-only routines that hot-reload from haven.toml.</p>
          </div>
          <span>{schedules.filter((schedule) => schedule.enabled).length} active</span>
        </div>
        <ScheduleList schedules={schedules} loading={schedulesLoading} />
      </section>
      <section className="panel automation-list">
        {data.automations.map((automation) => (
          <div className="automation-block" key={automation.id}>
            <div className="automation-row">
              <span><Workflow /></span>
              <div className="automation-copy">
                <b>{automation.name}</b>
                <small>
                  {automation.enabled ? t("automation.active") : t("automation.paused")} · WHEN {describeTrigger(automation)}{automation.conditions.length ? ` · AND ${automation.conditions.length} ${automation.conditions.length === 1 ? "condition" : "conditions"}` : ""} → THEN {automation.actions.length} {automation.actions.length === 1 ? "action" : "actions"}
                </small>
                <small className="automation-policy-summary">
                  {automation.policy.execution_mode === "single" ? "One run at a time" : automation.policy.execution_mode === "restart" ? "Latest trigger wins" : "Triggers queue"}
                  {automation.policy.hysteresis > 0 ? ` · ${automation.policy.hysteresis} reset margin` : ""}
                  {automation.policy.retry_attempts > 0 ? ` · ${automation.policy.retry_attempts} retries` : ""}
                </small>
              </div>
              <div className="automation-controls">
                <button
                  disabled={run.isPending && run.variables === automation.id}
                  onClick={() => run.mutate(automation.id)}
                >
                  {run.isPending && run.variables === automation.id ? "Running…" : t("automation.runNow")}
                </button>
                <button
                  className="icon-action"
                  onClick={() => setEditor({ open: true, automation })}
                  aria-label={`Edit ${automation.name}`}
                >
                  <Pencil />
                </button>
                <button
                  className="icon-action"
                  onClick={() => setExpanded((current) => current === automation.id ? undefined : automation.id)}
                  aria-label={`Recent runs for ${automation.name}`}
                >
                  <HistoryIcon />
                </button>
                <button
                  className="icon-action"
                  disabled={remove.isPending && remove.variables === automation.id}
                  onClick={() => remove.mutate(automation.id)}
                  aria-label={`Delete ${automation.name}`}
                >
                  <Trash2 />
                </button>
                <AutomationToggle
                  enabled={automation.enabled}
                  disabled={update.isPending && update.variables?.id === automation.id}
                  name={automation.name}
                  onChange={() => toggle(automation)}
                />
              </div>
            </div>
            {expanded === automation.id && (
              <div className="run-history">
                <strong>RECENT RUNS</strong>
                {runsLoading ? (
                  <p>Loading recent runs…</p>
                ) : runs.length ? (
                  runs.map((item) => (
                    <div className="run-row" key={item.id}>
                      <span className={`run-status run-${item.status}`}>
                        {item.status === "running" ? <LoaderCircle /> : item.status === "queued" ? <Clock3 /> : item.status === "succeeded" || item.status === "partially_succeeded" ? <Check /> : <XCircle />}
                      </span>
                      <div>
                        <b>{item.status.replaceAll("_", " ")}</b>
                        <small>{item.trigger.replaceAll("_", " ")} · {item.actions_executed} {item.actions_executed === 1 ? "action" : "actions"}</small>
                        {item.error && <small className="run-error">{item.error}</small>}
                      </div>
                      <time>{new Date(item.finished_at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}</time>
                    </div>
                  ))
                ) : (
                  <p>No runs recorded yet. Run this automation to test it.</p>
                )}
              </div>
            )}
          </div>
        ))}
      </section>
    </Page>
  );
}
