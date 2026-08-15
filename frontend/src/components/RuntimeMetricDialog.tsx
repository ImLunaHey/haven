import { Activity, X } from "lucide-react";
import { useState, useTransition } from "react";
import { HISTORY_RANGES, type HistoryRange } from "../historyRanges";
import type { Capability } from "../types";
import CapabilityHistoryChart from "./CapabilityHistoryChart";

export default function RuntimeMetricDialog({
  capability,
  onClose,
  title,
}: {
  capability: Capability;
  onClose: () => void;
  title: string;
}) {
  const [range, setRange] = useState<HistoryRange>("24h");
  const [isPending, startTransition] = useTransition();

  return (
    <section aria-labelledby="runtime-metric-title">
      <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Activity className="size-5" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 truncate text-base font-semibold" id="runtime-metric-title">{title}</h2>
          <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Locally recorded runtime history</p>
        </div>
        <button aria-label="Close" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
      </header>

      <div className="min-w-0 p-4">
        <div aria-busy={isPending} aria-label="History range" className={`mb-4 ml-auto flex w-fit rounded-md bg-[var(--surface-muted)] p-0.5 ${isPending ? "opacity-70" : ""}`}>
          {HISTORY_RANGES.map(({ value, shortLabel, label }) => (
            <button
              aria-label={label}
              aria-pressed={range === value}
              className={`rounded px-2.5 py-1.5 text-[9px] font-semibold ${range === value ? "bg-[var(--surface)] text-[var(--accent)] shadow-sm" : "text-[var(--text-muted)]"}`}
              key={value}
              onClick={() => startTransition(() => setRange(value))}
              title={label}
              type="button"
            >
              {shortLabel}
            </button>
          ))}
          <span className="sr-only" role="status">{isPending ? "Updating history…" : ""}</span>
        </div>
        <CapabilityHistoryChart capability={capability} range={range} />
      </div>
    </section>
  );
}
