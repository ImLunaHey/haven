import { CalendarClock, Check, Clock3, History as HistoryIcon, Layers3, ListChecks, LoaderCircle, Pencil, Plus, Trash2, Workflow, XCircle } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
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
import { openHavenDialog } from "../dialogs";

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
  const dialogs = useManager();
  const { data: schedules = [], isLoading: schedulesLoading } = useSchedulesQuery();
  const [view, setView] = useState<AutomationView>("automations");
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
  const openEditor = (automation?: Automation) => {
    openHavenDialog(dialogs, {
      id: automation ? `automation-${automation.id}` : "automation-new",
      ariaLabel: automation ? `Edit ${automation.name}` : "Create an automation",
      size: "xl",
      render: (close) => <AutomationEditor automation={automation} data={data} onClose={close} />,
    });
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
      <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [box-shadow:var(--panel-shadow)] [color:var(--text)] overflow-hidden">
        <header className="flex items-center justify-between gap-4 border-b border-[var(--separator)] px-4 py-3 max-sm:items-stretch">
          <div><h2 className="m-0 text-sm font-semibold">Automation rules</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Create and manage rules responding to your home.</p></div>
          <button className="inline-flex min-h-9 shrink-0 items-center gap-2 rounded-md bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={() => openEditor()} type="button"><Plus className="size-3.5" />{t("automation.new")}</button>
        </header>
        <div className="automation-list px-3.5 py-1 max-[720px]:px-3.5 max-[720px]:py-1.5">
        {data.automations.map((automation) => <div className="automation-block [&+.automation-block]:[border-top:1px_solid_#ebedf2] [&_.automation-row]:[border:0] [[data-theme=dark]_&+.automation-block]:[border-color:var(--separator)]" key={automation.id}><div className="automation-row [&_.icon-action]:[background:transparent] [&_.icon-action]:[color:#9aa4b4] [&_.icon-action]:[padding:6px] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&>span]:[background:var(--surface-muted)] [display:grid] [grid-template-columns:38px_minmax(0,1fr)_auto] [align-items:center] [gap:11px] [padding:12px_3px] [border-bottom:1px_solid_#ebedf2] [&>span]:[width:34px] [&>span]:[height:34px] [&>span]:[display:grid] [&>span]:[place-items:center] [&>span]:[border-radius:6px] [&>span]:[background:#edf3ff] [&>span]:[color:#3478f6] [&_b]:[font-size:11px] [&_small]:[font-size:9px] [&_small]:[color:var(--text-muted)] [&_small]:[margin-top:3px] [&_button]:[border:0] [&_button]:[color:#3478f6] [&_button]:[background:#edf3ff] [&_button]:[border-radius:var(--control-radius)] [&_button]:[padding:7px_12px] max-[720px]:[grid-template-columns:38px_minmax(0,1fr)] max-[720px]:[gap:11px] max-[720px]:[padding:16px_2px_12px] max-[720px]:[&_b]:[overflow-wrap:anywhere] max-[720px]:[&_small]:[overflow-wrap:anywhere] [border-color:var(--separator)] [&_button]:[min-height:32px]"><span><Workflow /></span><div className="automation-copy [display:flex] [min-width:0] [flex-direction:column]"><b>{automation.name}</b><small>{automation.enabled ? t("automation.active") : t("automation.paused")} · WHEN {describeTrigger(automation)}{automation.conditions.length ? ` · AND ${automation.conditions.length} ${automation.conditions.length === 1 ? "condition" : "conditions"}` : ""} → THEN {automation.actions.length} {automation.actions.length === 1 ? "action" : "actions"}</small><small className="automation-policy-summary [color:var(--text-subtle)]!">{automation.policy.execution_mode === "single" ? "One run at a time" : automation.policy.execution_mode === "restart" ? "Latest trigger wins" : "Triggers queue"}{automation.policy.hysteresis > 0 ? ` · ${automation.policy.hysteresis} reset margin` : ""}{automation.policy.retry_attempts > 0 ? ` · ${automation.policy.retry_attempts} retries` : ""}</small></div><div className="automation-controls [[data-theme=dark]_&>button:first-child]:[background:var(--surface-muted)] [[data-theme=dark]_&>button:first-child]:[color:var(--accent)] [[data-theme=dark]_&]:[border-color:var(--separator)] [display:flex] [align-items:center] [gap:5px] max-[720px]:[grid-column:1_/_-1] max-[720px]:[justify-content:flex-end] max-[720px]:[margin-top:2px] max-[720px]:[padding-top:11px] max-[720px]:[border-top:1px_solid_#edf0f4] max-[720px]:[&>button:first-child]:[margin-right:auto] [&_.icon-action]:[width:32px] [&_.icon-action]:[height:32px] [&_.icon-action]:[border-radius:var(--control-radius)] [&_.automation-toggle]:[display:flex] [&_.automation-toggle]:[flex:0_0_34px] [&_.automation-toggle]:[align-items:center] [&_.automation-toggle]:[justify-content:flex-start] [&_.automation-toggle]:[width:34px] [&_.automation-toggle]:[height:20px] [&_.automation-toggle]:[min-height:20px] [&_.automation-toggle]:[padding:2px] [&_.automation-toggle]:[border:1px_solid_color-mix(in_srgb,var(--text-muted)_42%,transparent)] [&_.automation-toggle]:[border-radius:999px] [&_.automation-toggle]:[color:inherit] [&_.automation-toggle]:[background:var(--surface-muted)] [&_.automation-toggle]:[box-shadow:inset_0_0_0_1px_color-mix(in_srgb,#000_3%,transparent)] [&_.automation-toggle]:[transition:border-color_160ms_ease,background_160ms_ease,box-shadow_160ms_ease] [&_.automation-toggle_span]:[display:block] [&_.automation-toggle_span]:[width:14px] [&_.automation-toggle_span]:[height:14px] [&_.automation-toggle_span]:[border-radius:50%] [&_.automation-toggle_span]:[background:#fff] [&_.automation-toggle_span]:[box-shadow:0_1px_3px_#0004] [&_.automation-toggle_span]:[transform:translateX(0)] [&_.automation-toggle_span]:[transition:transform_160ms_ease] [&_.automation-toggle[data-enabled=true]]:[border-color:var(--accent)] [&_.automation-toggle[data-enabled=true]]:[background:var(--accent)] [&_.automation-toggle[data-enabled=true]]:[box-shadow:none] [&_.automation-toggle[data-enabled=true]_span]:[transform:translateX(14px)] [&_.automation-toggle:hover:not(:disabled)]:[border-color:var(--accent)] [&_.automation-toggle:focus-visible]:[outline:2px_solid_color-mix(in_srgb,var(--accent)_45%,transparent)] [&_.automation-toggle:focus-visible]:[outline-offset:3px] [&_.automation-toggle:disabled]:[cursor:wait] [&_.automation-toggle:disabled]:[opacity:0.55] max-[720px]:[border-color:var(--separator)]"><button disabled={run.isPending && run.variables === automation.id} onClick={() => run.mutate(automation.id)}>{run.isPending && run.variables === automation.id ? "Running…" : t("automation.runNow")}</button><button aria-label={`Edit ${automation.name}`} className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" onClick={() => openEditor(automation)}><Pencil /></button><button aria-label={`Recent runs for ${automation.name}`} className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" onClick={() => openHistory(automation)}><HistoryIcon /></button><button aria-label={`Delete ${automation.name}`} className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" disabled={remove.isPending && remove.variables === automation.id} onClick={() => remove.mutate(automation.id)}><Trash2 /></button><AutomationToggle disabled={update.isPending && update.variables?.id === automation.id} enabled={automation.enabled} name={automation.name} onChange={() => toggle(automation)} /></div></div></div>)}
        {!data.automations.length && <div className="grid min-h-36 place-items-center text-center"><span><Workflow className="mx-auto size-5 text-[var(--text-muted)]" /><b className="mt-2 block text-xs">No automations yet</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Create a rule or install a routine pack.</small></span></div>}
        </div>
      </section>
    </>}

    {view === "routines" && <div className="grid gap-4"><SceneManager data={data} /><AutomationPacks /></div>}

    {view === "schedules" && <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] schedule-panel [margin-bottom:18px] [padding:16px_18px] max-[720px]:[padding:13px]"><div className="schedule-heading [display:flex] [align-items:center] [justify-content:space-between] [margin-bottom:8px] [&_h2]:[margin:0] [&_h2]:[font-size:14px] [&_p]:[margin:3px_0_0] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:10px] [&>span]:[color:#278d66] [&>span]:[font-size:9px]"><div><h2>Scheduled routines</h2><p>Read-only routines that hot-reload from haven.toml.</p></div><span>{schedules.filter((schedule) => schedule.enabled).length} active</span></div><ScheduleList loading={schedulesLoading} schedules={schedules} /></section>}

    {view === "history" && <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] overflow-hidden p-0!"><header className="flex items-center justify-between gap-3 border-b border-[var(--separator)] p-4 max-sm:flex-col max-sm:items-stretch"><div><h2 className="m-0 text-sm font-semibold">Run history</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">What ran, why it ran, and whether every action completed.</p></div><label className="flex items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 py-2 text-[9px] text-[var(--text-muted)]"><ListChecks className="size-3.5" /><span className="sr-only">Automation history</span><select aria-label="Automation history" className="border-0 bg-transparent text-[10px] text-[var(--text)] outline-none" onChange={(event) => setHistoryAutomationId(event.target.value)} value={historyAutomationId}>{data.automations.map((automation) => <option key={automation.id} value={automation.id}>{automation.name}</option>)}</select></label></header><div className="run-history [margin:0_7px_12px_55px] [padding:13px_15px] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [&>strong]:[font-size:9px] [&>strong]:[letter-spacing:1px] [&>strong]:[color:#8290a4] [&>p]:[font-size:11px] [&>p]:[color:#8290a4] [&>p]:[margin:10px_0_2px] [[data-theme=dark]_&]:[background:var(--surface-muted)] max-[720px]:[margin:0_0_12px] border-0! p-4!">{runsLoading ? <p>Loading recent runs…</p> : runs.length ? runs.map((item) => <div className="run-row [display:flex] [align-items:center] [gap:10px] [padding:10px_0] [border-top:1px_solid_#e5e8ee] [margin-top:8px] [&_div]:[display:flex] [&_div]:[flex:1] [&_div]:[flex-direction:column] [&_b]:[font-size:11px] [&_b]:[text-transform:capitalize] [&_small]:[font-size:9px] [&_small]:[color:#8793a5] [&_time]:[font-size:9px] [&_time]:[color:#8793a5] [&_time]:[font-variant-numeric:tabular-nums]" key={item.id}><span className={`run-status [display:grid] [place-items:center] [width:28px] [height:28px] [border-radius:var(--control-radius)] [color:var(--text-muted)] [background:var(--surface)] [&_svg]:[width:14px] run-${item.status}`}>{item.status === "running" ? <LoaderCircle /> : item.status === "queued" ? <Clock3 /> : item.status === "succeeded" || item.status === "partially_succeeded" ? <Check /> : <XCircle />}</span><div><b>{item.status.replaceAll("_", " ")}</b><small>{item.trigger.replaceAll("_", " ")} · {item.actions_executed} {item.actions_executed === 1 ? "action" : "actions"}</small>{item.error && <small className="run-error [color:var(--danger)]!">{item.error}</small>}</div><time>{new Date(item.finished_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</time></div>) : <p>{historyAutomationId ? "No runs recorded yet. Run this automation to test it." : "Create an automation to begin recording runs."}</p>}</div></section>}
  </Page>;
}
