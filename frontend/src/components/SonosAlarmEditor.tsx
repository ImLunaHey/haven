import { AlarmClock, Save, X } from "lucide-react";
import { useState } from "react";
import { useCreateSonosAlarm } from "../queries/useCreateSonosAlarm";
import { useUpdateSonosAlarm } from "../queries/useUpdateSonosAlarm";
import type { SonosAlarmInput, SonosAlarmSummary, SonosFavoriteSummary, SonosPlayerSummary } from "../types";

const fieldClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function SonosAlarmEditor({ players, favorites, alarm, onClose }: { players: SonosPlayerSummary[]; favorites: SonosFavoriteSummary[]; alarm?: SonosAlarmSummary; onClose: () => void }) {
  const create = useCreateSonosAlarm();
  const update = useUpdateSonosAlarm();
  const customExisting = Boolean(alarm && alarm.source_title === "Custom source" && !alarm.favorite_id);
  const [time, setTime] = useState(() => alarm?.start_time.slice(0, 5) ?? "07:00");
  const [recurrence, setRecurrence] = useState(alarm?.recurrence ?? "WEEKDAYS");
  const [playerId, setPlayerId] = useState(alarm?.player_id ?? players[0]?.id ?? "");
  const [source, setSource] = useState(customExisting ? "existing" : alarm?.favorite_id ?? "chime");
  const [volume, setVolume] = useState(alarm?.volume ?? 20);
  const [linked, setLinked] = useState(alarm?.include_linked_zones ?? false);
  const mutation = alarm ? update : create;
  const sourceInput: SonosAlarmInput["source"] = source === "chime" ? { type: "chime" } : source === "existing" ? { type: "existing" } : { type: "favorite", favorite_id: source };
  const input: SonosAlarmInput = { start_time: `${time}:00`, duration: alarm?.duration ?? null, recurrence, enabled: alarm?.enabled ?? true, player_id: playerId, source: sourceInput, play_mode: alarm?.play_mode ?? "normal", volume, include_linked_zones: linked };

  return <form className="mt-3 min-w-0 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" onSubmit={(event) => { event.preventDefault(); if (alarm) update.mutate({ id: alarm.id, input }, { onSuccess: onClose }); else create.mutate(input, { onSuccess: onClose }); }}>
    <div className="mb-3 flex items-center justify-between gap-2"><h4 className="m-0 flex items-center gap-2 text-xs font-semibold"><AlarmClock className="size-4 text-[var(--accent)]" />{alarm ? "Edit alarm" : "New alarm"}</h4><button aria-label="Close alarm editor" className="grid size-8 place-items-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--surface)]" onClick={onClose} type="button"><X className="size-3.5" /></button></div>
    <div className="grid min-w-0 grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid min-w-0 gap-1 text-[9px] font-medium text-[var(--text-muted)]">Time<input aria-label="Alarm time" className={fieldClass} onChange={(event) => setTime(event.target.value)} required type="time" value={time} /></label>
      <label className="grid min-w-0 gap-1 text-[9px] font-medium text-[var(--text-muted)]">Repeat<select aria-label="Alarm recurrence" className={fieldClass} onChange={(event) => setRecurrence(event.target.value)} value={recurrence}><option value="ONCE">Once</option><option value="WEEKDAYS">Weekdays</option><option value="WEEKENDS">Weekends</option><option value="DAILY">Every day</option><option value="ON_12345">Monday–Friday</option><option value="ON_67">Saturday–Sunday</option></select></label>
      <label className="grid min-w-0 gap-1 text-[9px] font-medium text-[var(--text-muted)]">Room<select aria-label="Alarm player" className={fieldClass} onChange={(event) => setPlayerId(event.target.value)} required value={playerId}>{players.map((player) => <option key={player.id} value={player.id}>{player.name}</option>)}</select></label>
      <label className="grid min-w-0 gap-1 text-[9px] font-medium text-[var(--text-muted)]">Sound<select aria-label="Alarm sound" className={fieldClass} onChange={(event) => setSource(event.target.value)} value={source}>{customExisting && <option value="existing">Keep custom source</option>}<option value="chime">Sonos chime</option>{favorites.map((favorite) => <option key={favorite.id} value={favorite.id}>{favorite.title}</option>)}</select></label>
    </div>
    <label className="mt-3 grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Volume <span className="text-[var(--text)]">{volume}%</span><input aria-label="Alarm volume" className="w-full accent-[var(--accent)]" max="100" min="1" onChange={(event) => setVolume(Number(event.target.value))} type="range" value={volume} /></label>
    <label className="mt-3 flex min-h-10 items-center justify-between gap-3 rounded-lg bg-[var(--surface)] px-3 text-[10px]"><span><b className="block">Include grouped rooms</b><small className="text-[8px] text-[var(--text-muted)]">Play in every room linked at alarm time</small></span><input aria-label="Include grouped rooms" checked={linked} className="size-4 accent-[var(--accent)]" onChange={(event) => setLinked(event.target.checked)} type="checkbox" /></label>
    <button className="mt-3 inline-flex min-h-10 w-full items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-40" disabled={!playerId || mutation.isPending} type="submit"><Save className="size-3.5" />{alarm ? "Save alarm" : "Create alarm"}</button>
    {mutation.isError && <p className="mb-0 mt-2 text-[9px] text-[var(--danger)]" role="alert">The Sonos system could not save this alarm.</p>}
  </form>;
}
