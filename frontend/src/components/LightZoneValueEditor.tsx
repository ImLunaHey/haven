import { Palette } from "lucide-react";
import type { LightColor } from "../types";
import { applyLightZonePreset, hexToLightColor, lightColorToHex, type LightZonePreset } from "./lightZoneModel";

const zoneKey = (position: number) => `zone:${position}`;

const presets: Array<{ id: LightZonePreset; label: string }> = [
  { id: "warm", label: "Warm glow" },
  { id: "rainbow", label: "Spectrum" },
  { id: "calm", label: "Calm" },
  { id: "bright", label: "Bright" },
];

export default function LightZoneValueEditor({ colors, disabled = false, onChange }: { colors: LightColor[]; disabled?: boolean; onChange: (colors: LightColor[]) => void }) {
  const updateZone = (index: number, hex: string) => onChange(colors.map((color, candidate) => candidate === index ? hexToLightColor(hex, color) : color));
  return <div aria-label="Light zone editor" className="min-w-0">
    <div className="mb-3 flex flex-wrap items-center gap-2"><Palette className="size-3.5 text-[var(--text-muted)]" />{presets.map((preset) => <button type="button" key={preset.id} disabled={disabled} onClick={() => onChange(applyLightZonePreset(colors, preset.id))} className="min-h-8 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[9px] font-semibold transition hover:bg-[var(--surface)] disabled:opacity-45">{preset.label}</button>)}</div>
    <div className="grid grid-cols-[repeat(auto-fit,minmax(42px,1fr))] gap-2">
      {colors.map((color, index) => <label key={zoneKey(index)} className="group relative grid aspect-square min-w-0 cursor-pointer place-items-center overflow-hidden rounded-lg border border-black/10 shadow-sm focus-within:ring-2 focus-within:ring-[var(--accent)]" style={{ backgroundColor: lightColorToHex(color) }} title={`Zone ${index + 1}`}><span className="rounded bg-black/35 px-1.5 py-0.5 text-[8px] font-semibold text-white opacity-0 backdrop-blur-sm transition group-hover:opacity-100 group-focus-within:opacity-100">{index + 1}</span><input className="absolute inset-0 cursor-pointer opacity-0" type="color" aria-label={`Zone ${index + 1}`} disabled={disabled} value={lightColorToHex(color)} onChange={(event) => updateZone(index, event.target.value)} /></label>)}
    </div>
  </div>;
}
