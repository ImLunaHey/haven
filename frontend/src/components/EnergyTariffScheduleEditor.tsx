import { Clock3, Plus, Trash2 } from "lucide-react";
import type { EnergyTariffSchedulePeriod } from "../types";
import { readNumberInput } from "../utils/inputNumbers";

const daySets = {
  every_day: [0, 1, 2, 3, 4, 5, 6],
  weekdays: [0, 1, 2, 3, 4],
  weekend: [5, 6],
};

export default function EnergyTariffScheduleEditor({ periods, onChange, inputClass }: { periods: EnergyTariffSchedulePeriod[]; onChange: (periods: EnergyTariffSchedulePeriod[]) => void; inputClass: string }) {
  const change = (index: number, patch: Partial<EnergyTariffSchedulePeriod>) => onChange(periods.map((period, candidate) => candidate === index ? { ...period, ...patch } : period));
  const add = () => onChange([...periods, {
    id: `rate_${Date.now()}`,
    label: "Off peak",
    start_minute: 30,
    end_minute: 330,
    weekdays: daySets.every_day,
    unit_rate_minor_per_kwh: 10,
  }]);
  return (
    <div className="col-span-full rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)]/35 p-3">
      <div className="flex items-center justify-between gap-3"><span><b className="flex items-center gap-1.5 text-[10px]"><Clock3 className="size-3.5 text-[var(--accent)]" />Time-of-use rates</b><small className="mt-0.5 block text-[8px] text-[var(--text-muted)]">Scheduled prices override the base rate during matching times. Uncovered time uses your fixed rate or the price cap.</small></span><button className="secondary min-h-8 shrink-0 text-[9px]" onClick={add} type="button"><Plus className="size-3" />Add period</button></div>
      {periods.length > 0 && <div className="mt-3 grid gap-2">{periods.map((period, index) => (
        <div className="grid grid-cols-[1.2fr_1fr_1fr_1fr_1fr_auto] items-end gap-2 max-[900px]:grid-cols-3 max-[580px]:grid-cols-1" key={period.id}>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Label<input aria-label={`Rate ${index + 1} label`} className={inputClass} maxLength={80} onChange={(event) => change(index, { label: event.target.value })} value={period.label} /></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">From<input aria-label={`Rate ${index + 1} start`} className={inputClass} onChange={(event) => change(index, { start_minute: timeToMinutes(event.target.value) })} step="1800" type="time" value={minutesToTime(period.start_minute)} /></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Until<input aria-label={`Rate ${index + 1} end`} className={inputClass} onChange={(event) => change(index, { end_minute: timeToMinutes(event.target.value) })} step="1800" type="time" value={minutesToTime(period.end_minute)} /></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Days<select aria-label={`Rate ${index + 1} days`} className={inputClass} onChange={(event) => change(index, { weekdays: daySets[event.target.value as keyof typeof daySets] })} value={daySetName(period.weekdays)}><option value="every_day">Every day</option><option value="weekdays">Weekdays</option><option value="weekend">Weekend</option></select></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Price (p/kWh)<input aria-label={`Rate ${index + 1} price`} className={inputClass} max="1000" min="0" onChange={(event) => change(index, { unit_rate_minor_per_kwh: readNumberInput(event.currentTarget, period.unit_rate_minor_per_kwh) })} step="0.01" type="number" value={period.unit_rate_minor_per_kwh} /></label>
          <button aria-label={`Remove ${period.label}`} className="grid size-9 place-items-center rounded-md border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => onChange(periods.filter((_, candidate) => candidate !== index))} type="button"><Trash2 className="size-3.5" /></button>
        </div>
      ))}</div>}
    </div>
  );
}

function minutesToTime(minutes: number) {
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

function timeToMinutes(value: string) {
  const [hours = "0", minutes = "0"] = value.split(":");
  return Number(hours) * 60 + Number(minutes);
}

function daySetName(days: number[]): keyof typeof daySets {
  const value = [...days].sort().join(",");
  if (value === daySets.weekdays.join(",")) return "weekdays";
  if (value === daySets.weekend.join(",")) return "weekend";
  return "every_day";
}
