import type { TflModeId } from "../tflModes";
import { TFL_MODES, tflModeForLine } from "../tflModes";
import type { TflOverview } from "../types";

export default function TflModeFilters({ transport, selectedModes, onToggle, zoom }: { transport: TflOverview | null | undefined; selectedModes: ReadonlySet<TflModeId>; onToggle: (mode: TflModeId, checked: boolean) => void; zoom: number }) {
  return <div aria-label="TfL map services" className="flex flex-wrap items-center gap-3" role="group">
    <span className="font-semibold">TfL</span>
    {TFL_MODES.map((mode) => {
      const trainCount = transport?.vehicles.filter((vehicle) => tflModeForLine(vehicle.line_id) === mode.id).length ?? 0;
      return <label className="flex cursor-pointer items-center gap-1.5" key={mode.id}><input aria-label={`Show ${mode.label} on map`} checked={selectedModes.has(mode.id)} disabled={!transport} onChange={(event) => onToggle(mode.id, event.target.checked)} type="checkbox" />{mode.label}{zoom >= 8 && transport && <span className="text-[var(--text-muted)]">{trainCount}</span>}</label>;
    })}
    {zoom < 8 && transport && <span className="text-[var(--text-muted)]">zoom into London</span>}
  </div>;
}
