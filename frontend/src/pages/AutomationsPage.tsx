import { CalendarClock, Check, Clock3, History as HistoryIcon, Layers3, ListChecks, LoaderCircle, Pencil, Plus, Trash2, Workflow, XCircle } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { AppData } from "../appTypes";
import AutomationEditor from "../components/AutomationEditor";
import AutomationPacks from "../components/AutomationPacks";
import AutomationToggle from "../components/AutomationToggle";
import Page from "../components/Page";
import SceneManager from "../components/SceneManager";
import ScheduleList from "../components/ScheduleList";
import { useAutomationRunsQuery } from "../queries/useAutomationRunsQuery";
import { useDeleteAutomation } from "../queries/useDeleteAutomation";
import { useRunAutomation } from "../queries/useRunAutomation";
import { useSchedulesQuery } from "../queries/useSchedulesQuery";
import { useUpdateAutomation } from "../queries/useUpdateAutomation";
import type { Automation } from "../types";

type AutomationView = "automations" | "routines" | "schedules" | "history";

function describeTrigger(automation: Automation) {
  const description = (() => {
    switch (automation.trigger.type) {
    case "numeric_above": return `a value rises above ${automation.trigger.value}`;
    case "numeric_below": return `a value falls below ${automation.trigger.value}`;
    case "boolean_became_true": return "something becomes active";
    case "boolean_became_false": return "something becomes inactive";
    case "capability_changed": return "a value changes";
    case "event_received": return automation.trigger.value ? `the “${automation.trigger.value}” event is received` : "a device event is received";
    case "time": return `it is ${automation.trigger.time}`;
    case "household_mode_changed": return `the household becomes ${automation.trigger.mode}`;
    case "camera_event": return `a camera reports ${automation.trigger.detection?.replaceAll("_", " ") ?? automation.trigger.kind?.replaceAll("_", " ") ?? "activity"}`;
    case "media_playback": return `${automation.trigger.device_name ?? "media player"} becomes ${automation.trigger.state}`;
    case "manual": return "you run it";
    }
  })();
  return automation.policy.for_seconds > 0 ? `${description} for ${automation.policy.for_seconds} seconds` : description;
}

export default function AutomationsPage({ data }: { data: AppData; reload: () => Promise<void> }) {
  const { t } = useTranslation();
  const { data: schedules = [], isLoading: schedulesLoading } = useSchedulesQuery();
  const [view, setView] = useState<AutomationView>("automations");
  const [editor, setEditor] = useState<{ open: boolean; automation?: Automation }>({ open: false });
  const [historyAutomationId, setHistoryAutomationId] = useState(data.automations[0]?.id ?? "");
  const { data: runs = [], isLoading: runsLoading } = useAutomationRunsQuery(view === "history" ? historyAutomationId : undefined);
  const update = useUpdateAutomation();
  const remove = useDeleteAutomation();
  const run = useRunAutomation();
  const active = data.automations.filter((automation) => automation.enabled).length;

  const toggle = (automation: Automation) => update.mutate({ id: automation.id, input: { name: automation.name, enabled: !automation.enabled, trigger: automation.trigger, conditions: automation.conditions ?? [], actions: automation.actions, cooldown_seconds: automation.cooldown_seconds, policy: automation.policy } });
  const openHistory = (automation: Automation) => {
    setHistoryAutomationId(automation.id);
    setView("history");
  };

  return <Page title={t("automation.title")} sub={t("automation.subtitle")}>
    <section className="mb-5 grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1">
      <div className="flex items-center justify-between border-r border-[var(--separator)] px-4 py-3 max-sm:border-b max-sm:border-r-0"><span><b className="block text-[11px]">Automations</b><small className="text-[9px] text-[var(--text-muted)]">Rules responding to the home</small></span><strong className="text-sm">{active}/{data.automations.length}</strong></div>
      <div className="flex items-center justify-between border-r border-[var(--separator)] px-4 py-3 max-sm:border-b max-sm:border-r-0"><span><b className="block text-[11px]">Scenes</b><small className="text-[9px] text-[var(--text-muted)]">Coordinated device states</small></span><strong className="text-sm">{data.scenes.length}</strong></div>
      <div className="flex items-center justify-between px-4 py-3"><span><b className="block text-[11px]">Schedules</b><small className="text-[9px] text-[var(--text-muted)]">Active timed routines</small></span><strong className="text-sm">{schedules.filter((schedule) => schedule.enabled).length}</strong></div>
    </section>

    <nav aria-label="Automation sections" className="mb-5 grid grid-cols-4 rounded-lg bg-[var(--surface-muted)] p-1 max-sm:grid-cols-2">
      {([["automations", Workflow, "Automations"], ["routines", Layers3, "Routines"], ["schedules", CalendarClock, "Schedules"], ["history", HistoryIcon, "Run history"]] as const).map(([id, Icon, label]) => <button aria-current={view === id ? "page" : undefined} className={`inline-flex min-h-10 items-center justify-center gap-2 rounded-md px-3 text-[10px] font-semibold ${view === id ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "bg-transparent text-[var(--text-muted)]"}`} key={id} onClick={() => setView(id)} type="button"><Icon className="size-3.5" />{label}</button>)}
    </nav>

    {view === "automations" && <>
      <div className="page-actions"><button className="primary" onClick={() => setEditor({ open: !editor.open })}><Plus />{t("automation.new")}</button></div>
      {editor.open && <AutomationEditor automation={editor.automation} data={data} key={editor.automation?.id ?? "new"} onClose={() => setEditor({ open: false })} />}
      <section className="panel automation-list">
        {data.automations.map((automation) => <div className="automation-block" key={automation.id}><div className="automation-row"><span><Workflow /></span><div className="automation-copy"><b>{automation.name}</b><small>{automation.enabled ? t("automation.active") : t("automation.paused")} · WHEN {describeTrigger(automation)}{automation.conditions.length ? ` · AND ${automation.conditions.length} ${automation.conditions.length === 1 ? "condition" : "conditions"}` : ""} → THEN {automation.actions.length} {automation.actions.length === 1 ? "action" : "actions"}</small><small className="automation-policy-summary">{automation.policy.execution_mode === "single" ? "One run at a time" : automation.policy.execution_mode === "restart" ? "Latest trigger wins" : "Triggers queue"}{automation.policy.hysteresis > 0 ? ` · ${automation.policy.hysteresis} reset margin` : ""}{automation.policy.retry_attempts > 0 ? ` · ${automation.policy.retry_attempts} retries` : ""}</small></div><div className="automation-controls"><button disabled={run.isPending && run.variables === automation.id} onClick={() => run.mutate(automation.id)}>{run.isPending && run.variables === automation.id ? "Running…" : t("automation.runNow")}</button><button aria-label={`Edit ${automation.name}`} className="icon-action" onClick={() => setEditor({ open: true, automation })}><Pencil /></button><button aria-label={`Recent runs for ${automation.name}`} className="icon-action" onClick={() => openHistory(automation)}><HistoryIcon /></button><button aria-label={`Delete ${automation.name}`} className="icon-action" disabled={remove.isPending && remove.variables === automation.id} onClick={() => remove.mutate(automation.id)}><Trash2 /></button><AutomationToggle disabled={update.isPending && update.variables?.id === automation.id} enabled={automation.enabled} name={automation.name} onChange={() => toggle(automation)} /></div></div></div>)}
        {!data.automations.length && <div className="grid min-h-36 place-items-center text-center"><span><Workflow className="mx-auto size-5 text-[var(--text-muted)]" /><b className="mt-2 block text-xs">No automations yet</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Create a rule or install a routine pack.</small></span></div>}
      </section>
    </>}

    {view === "routines" && <div className="grid gap-4"><SceneManager data={data} /><AutomationPacks /></div>}

    {view === "schedules" && <section className="panel schedule-panel"><div className="schedule-heading"><div><h2>Scheduled routines</h2><p>Read-only routines that hot-reload from haven.toml.</p></div><span>{schedules.filter((schedule) => schedule.enabled).length} active</span></div><ScheduleList loading={schedulesLoading} schedules={schedules} /></section>}

    {view === "history" && <section className="panel overflow-hidden p-0!"><header className="flex items-center justify-between gap-3 border-b border-[var(--separator)] p-4 max-sm:flex-col max-sm:items-stretch"><div><h2 className="m-0 text-sm font-semibold">Run history</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">What ran, why it ran, and whether every action completed.</p></div><label className="flex items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 py-2 text-[9px] text-[var(--text-muted)]"><ListChecks className="size-3.5" /><span className="sr-only">Automation history</span><select aria-label="Automation history" className="border-0 bg-transparent text-[10px] text-[var(--text)] outline-none" onChange={(event) => setHistoryAutomationId(event.target.value)} value={historyAutomationId}>{data.automations.map((automation) => <option key={automation.id} value={automation.id}>{automation.name}</option>)}</select></label></header><div className="run-history border-0! p-4!">{runsLoading ? <p>Loading recent runs…</p> : runs.length ? runs.map((item) => <div className="run-row" key={item.id}><span className={`run-status run-${item.status}`}>{item.status === "running" ? <LoaderCircle /> : item.status === "queued" ? <Clock3 /> : item.status === "succeeded" || item.status === "partially_succeeded" ? <Check /> : <XCircle />}</span><div><b>{item.status.replaceAll("_", " ")}</b><small>{item.trigger.replaceAll("_", " ")} · {item.actions_executed} {item.actions_executed === 1 ? "action" : "actions"}</small>{item.error && <small className="run-error">{item.error}</small>}</div><time>{new Date(item.finished_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</time></div>) : <p>{historyAutomationId ? "No runs recorded yet. Run this automation to test it." : "Create an automation to begin recording runs."}</p>}</div></section>}
  </Page>;
}
