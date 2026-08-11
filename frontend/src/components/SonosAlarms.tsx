import { AlarmClock, Pencil, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useDeleteSonosAlarm } from "../queries/useDeleteSonosAlarm";
import { useSetSonosAlarmEnabled } from "../queries/useSetSonosAlarmEnabled";
import type { SonosAlarmSummary, SonosFavoriteSummary, SonosPlayerSummary } from "../types";
import SonosAlarmEditor from "./SonosAlarmEditor";

export default function SonosAlarms({ alarms, players, favorites }: { alarms: SonosAlarmSummary[]; players: SonosPlayerSummary[]; favorites: SonosFavoriteSummary[] }) {
  const enabled = useSetSonosAlarmEnabled();
  const remove = useDeleteSonosAlarm();
  const [editing, setEditing] = useState<SonosAlarmSummary | "new" | null>(null);
  const playerName = (id: string) => players.find((player) => player.id === id)?.name ?? "Unknown room";
  const pending = enabled.isPending || remove.isPending;

  return <section className="mt-5 min-w-0" aria-labelledby="sonos-alarms-title">
    <div className="mb-2 flex min-w-0 items-center justify-between gap-3"><div className="min-w-0"><h2 className="m-0 text-xs font-semibold" id="sonos-alarms-title">Wake up naturally</h2><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Alarms live on the speakers and continue without Haven</p></div><button className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[9px] font-semibold hover:border-[var(--separator-strong)]" onClick={() => setEditing("new")} type="button"><Plus className="size-3" />Add alarm</button></div>
    {alarms.length > 0 ? <div className="min-w-0 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]">{alarms.map((alarm) => <article className="flex min-w-0 items-center gap-3 border-b border-[var(--separator)] p-3 last:border-b-0" key={alarm.id}><span className={`grid size-9 shrink-0 place-items-center rounded-lg ${alarm.enabled ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}><AlarmClock className="size-4" /></span><div className="min-w-0 flex-1"><div className="flex min-w-0 items-baseline gap-2"><b className="shrink-0 text-sm tabular-nums">{alarm.start_time.slice(0, 5)}</b><span className="truncate text-[9px] font-medium">{playerName(alarm.player_id)}</span></div><p className="m-0 mt-0.5 truncate text-[8px] text-[var(--text-muted)]">{alarm.source_title} · {recurrenceLabel(alarm.recurrence)} · {alarm.volume}%</p></div><button aria-checked={alarm.enabled} aria-label={`${alarm.enabled ? "Disable" : "Enable"} ${playerName(alarm.player_id)} alarm`} className={`relative h-6 w-10 shrink-0 rounded-full transition disabled:opacity-40 ${alarm.enabled ? "bg-[var(--accent)]" : "bg-[var(--separator-strong)]"}`} disabled={pending} onClick={() => enabled.mutate({ id: alarm.id, enabled: !alarm.enabled })} role="switch" type="button"><span className={`absolute top-0.5 size-5 rounded-full bg-white shadow-sm transition ${alarm.enabled ? "left-[18px]" : "left-0.5"}`} /></button><button aria-label={`Edit ${playerName(alarm.player_id)} alarm`} className="grid size-8 shrink-0 place-items-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)]" onClick={() => setEditing(alarm)} type="button"><Pencil className="size-3.5" /></button><button aria-label={`Delete ${playerName(alarm.player_id)} alarm`} className="grid size-8 shrink-0 place-items-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--danger)]" disabled={pending} onClick={() => remove.mutate(alarm.id)} type="button"><Trash2 className="size-3.5" /></button></article>)}</div> : <div className="rounded-xl border border-dashed border-[var(--separator)] p-5 text-center"><AlarmClock className="mx-auto size-5 text-[var(--text-muted)]" /><p className="mb-0 mt-2 text-[9px] text-[var(--text-muted)]">No Sonos alarms yet.</p></div>}
    {editing && <SonosAlarmEditor alarm={editing === "new" ? undefined : editing} favorites={favorites} onClose={() => setEditing(null)} players={players} />}
    {(enabled.isError || remove.isError) && <p className="mt-2 text-[9px] text-[var(--danger)]" role="alert">The Sonos system could not change that alarm.</p>}
  </section>;
}

function recurrenceLabel(recurrence: string) {
  const labels: Record<string, string> = { ONCE: "Once", DAILY: "Every day", WEEKDAYS: "Weekdays", WEEKENDS: "Weekends", ON_12345: "Weekdays", ON_67: "Weekends" };
  return labels[recurrence] ?? recurrence.toLowerCase().replaceAll("_", " ");
}
