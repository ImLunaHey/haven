import { Grid3X3, Palette } from "lucide-react";
import { useState } from "react";
import type { LightMatrix } from "../types";
import { applyLightZonePreset, hexToLightColor, lightColorToHex, type LightZonePreset } from "./lightZoneModel";

const pixelKey = (panel: number, position: number) => `${panel}:${position}`;

const presets: Array<{ id: LightZonePreset; label: string }> = [
  { id: "warm", label: "Warm glow" },
  { id: "rainbow", label: "Spectrum" },
  { id: "calm", label: "Calm" },
  { id: "bright", label: "Bright" },
];

export default function LightMatrixValueEditor({ matrix, disabled = false, onChange }: { matrix: LightMatrix; disabled?: boolean; onChange: (matrix: LightMatrix) => void }) {
  const [selectedIndex, setSelectedIndex] = useState(0);
  const selected = matrix.tiles[Math.min(selectedIndex, matrix.tiles.length - 1)];
  if (!selected) return null;
  const updateTile = (colors: typeof selected.colors) => onChange({ ...matrix, tiles: matrix.tiles.map((tile) => tile.index === selected.index ? { ...tile, colors } : tile) });
  const updatePixel = (index: number, hex: string) => updateTile(selected.colors.map((color, candidate) => candidate === index ? hexToLightColor(hex, color) : color));
  const applyPreset = (preset: LightZonePreset) => onChange({ ...matrix, tiles: matrix.tiles.map((tile) => ({ ...tile, colors: applyLightZonePreset(tile.colors, preset) })) });
  return <div className="min-w-0" aria-label="Light matrix editor">
    <div className="mb-3 flex flex-wrap items-center gap-2"><Palette className="size-3.5 text-[var(--text-muted)]" />{presets.map((preset) => <button type="button" key={preset.id} disabled={disabled} onClick={() => applyPreset(preset.id)} className="min-h-8 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[9px] font-semibold transition hover:bg-[var(--surface)] disabled:opacity-45">{preset.label}</button>)}</div>
    {matrix.tiles.length > 1 && <div className="mb-3 flex flex-wrap gap-2" aria-label="Matrix panels">{matrix.tiles.map((tile) => <button type="button" key={tile.index} disabled={disabled} aria-pressed={tile.index === selected.index} onClick={() => setSelectedIndex(tile.index)} className={`inline-flex min-h-8 items-center gap-1.5 rounded-lg border px-3 text-[9px] font-semibold ${tile.index === selected.index ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent)]" : "border-[var(--separator)] bg-[var(--surface-muted)]"}`}><Grid3X3 className="size-3" />Panel {tile.index + 1}</button>)}</div>}
    <div className="mx-auto grid w-full max-w-sm gap-1.5" style={{ gridTemplateColumns: `repeat(${selected.width}, minmax(0, 1fr))` }}>
      {selected.colors.map((color, index) => <label key={pixelKey(selected.index, index)} className="group relative grid aspect-square min-w-0 cursor-pointer place-items-center overflow-hidden rounded-md border border-black/10 shadow-sm focus-within:ring-2 focus-within:ring-[var(--accent)]" style={{ backgroundColor: lightColorToHex(color) }} title={`Panel ${selected.index + 1}, pixel ${index + 1}`}><span className="rounded bg-black/35 px-1 py-0.5 text-[7px] font-semibold text-white opacity-0 backdrop-blur-sm transition group-hover:opacity-100 group-focus-within:opacity-100">{index + 1}</span><input type="color" className="absolute inset-0 cursor-pointer opacity-0" aria-label={`Panel ${selected.index + 1} pixel ${index + 1}`} disabled={disabled} value={lightColorToHex(color)} onChange={(event) => updatePixel(index, event.target.value)} /></label>)}
    </div>
    <p className="mb-0 mt-3 text-center text-[8px] text-[var(--text-muted)]">{selected.width} × {selected.height} · position {selected.x.toFixed(1)}, {selected.y.toFixed(1)}</p>
  </div>;
}
