import { MoveRight, Sparkles, Timer } from "lucide-react";
import type { LightingEffect, LightingEffectMode } from "../types";
import LightZoneValueEditor from "./LightZoneValueEditor";
import { effectWithMode, lightingEffectLabels } from "./lightingEffectModel";

export default function LightingEffectValueEditor({ effect, options, disabled = false, onChange }: { effect: LightingEffect; options: string[]; disabled?: boolean; onChange: (effect: LightingEffect) => void }) {
  const modes = options.filter((option): option is LightingEffectMode => option in lightingEffectLabels);
  const hasPalette = effect.mode === "morph" || effect.mode.startsWith("sky_");
  return <div className="min-w-0 space-y-4" aria-label="Firmware effect editor">
    <div className="flex flex-wrap gap-2" role="group" aria-label="Effect mode">
      {modes.map((mode) => <button type="button" key={mode} disabled={disabled} aria-pressed={effect.mode === mode} onClick={() => onChange(effectWithMode(effect, mode))} className={`min-h-9 rounded-lg border px-3 text-[10px] font-semibold transition ${effect.mode === mode ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent)]" : "border-[var(--separator)] bg-[var(--surface-muted)] hover:bg-[var(--surface)]"}`}>{lightingEffectLabels[mode]}</button>)}
    </div>
    {effect.mode !== "off" && <div className="grid gap-3 sm:grid-cols-2">
      <label className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
        <span className="mb-2 flex items-center justify-between gap-3 text-[9px] font-semibold"><span className="inline-flex items-center gap-1.5"><Sparkles className="size-3 text-[var(--accent)]" />Cycle speed</span><b>{(effect.speed_ms / 1_000).toFixed(1)}s</b></span>
        <input aria-label="Effect cycle speed" className="w-full accent-[var(--accent)]" type="range" min="500" max="20000" step="500" disabled={disabled} value={effect.speed_ms} onChange={(event) => onChange({ ...effect, speed_ms: Number(event.target.value) })} />
      </label>
      <label className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
        <span className="mb-2 inline-flex items-center gap-1.5 text-[9px] font-semibold"><Timer className="size-3 text-[var(--accent)]" />Run for</span>
        <select aria-label="Effect duration" className="w-full rounded-md border border-[var(--separator)] bg-[var(--surface)] px-2 py-1.5 text-[10px]" disabled={disabled} value={effect.remaining_seconds} onChange={(event) => onChange({ ...effect, remaining_seconds: Number(event.target.value) })}>
          <option value="0">Until stopped</option><option value="60">1 minute</option><option value="300">5 minutes</option><option value="900">15 minutes</option><option value="3600">1 hour</option>
        </select>
      </label>
    </div>}
    {effect.mode === "move" && <div className="flex flex-wrap items-center gap-2"><MoveRight className="size-3.5 text-[var(--text-muted)]" /><span className="mr-1 text-[9px] font-semibold text-[var(--text-muted)]">Direction</span>{(["forward", "reverse"] as const).map((direction) => <button type="button" key={direction} disabled={disabled} aria-pressed={effect.direction === direction} onClick={() => onChange({ ...effect, direction })} className={`min-h-8 rounded-lg border px-3 text-[9px] font-semibold capitalize ${effect.direction === direction ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent)]" : "border-[var(--separator)] bg-[var(--surface-muted)]"}`}>{direction}</button>)}</div>}
    {hasPalette && <div><p className="mb-2 text-[9px] font-semibold text-[var(--text-muted)]">Effect palette</p><LightZoneValueEditor colors={effect.palette} disabled={disabled} onChange={(palette) => onChange({ ...effect, palette })} /></div>}
  </div>;
}

