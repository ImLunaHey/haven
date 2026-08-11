import { Palette } from "lucide-react";
import type { LightColor } from "../types";
import { hexToLightColor, lightColorToHex } from "./lightZoneModel";

export default function ButtonBacklightColorEditor({
  label,
  color,
  disabled = false,
  onChange,
}: {
  label: string;
  color: LightColor;
  disabled?: boolean;
  onChange: (color: LightColor) => void;
}) {
  const update = (patch: Partial<LightColor>) => onChange({ ...color, ...patch });
  return (
    <section className="min-w-0 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3" aria-label={`${label} backlight`}>
      <header className="mb-3 flex items-center gap-3">
        <label className="relative grid size-10 shrink-0 cursor-pointer place-items-center overflow-hidden rounded-xl border border-black/10 shadow-sm focus-within:ring-2 focus-within:ring-[var(--accent)]" style={{ backgroundColor: lightColorToHex(color) }}>
          <Palette className="size-4 text-white drop-shadow" />
          <input className="absolute inset-0 cursor-pointer opacity-0" type="color" aria-label={`${label} colour`} disabled={disabled} value={lightColorToHex(color)} onChange={(event) => onChange(hexToLightColor(event.target.value, color))} />
        </label>
        <div className="min-w-0"><strong className="block text-[11px]">{label}</strong><span className="mt-0.5 block text-[9px] text-[var(--text-muted)]">Physical key illumination</span></div>
        <span className="ml-auto rounded-md bg-[var(--surface)] px-2 py-1 text-[9px] font-semibold text-[var(--text-muted)]">{Math.round(color.brightness)}%</span>
      </header>
      <div className="space-y-3">
        <label className="block text-[9px] font-medium text-[var(--text-muted)]"><span className="mb-1 flex justify-between"><span>Saturation</span><b>{Math.round(color.saturation)}%</b></span><input className="w-full accent-[var(--accent)]" type="range" min="0" max="100" step="1" aria-label={`${label} saturation`} disabled={disabled} value={color.saturation} onChange={(event) => update({ saturation: Number(event.target.value) })} /></label>
        <label className="block text-[9px] font-medium text-[var(--text-muted)]"><span className="mb-1 flex justify-between"><span>Brightness</span><b>{Math.round(color.brightness)}%</b></span><input className="w-full accent-[var(--accent)]" type="range" min="0" max="100" step="1" aria-label={`${label} brightness`} disabled={disabled} value={color.brightness} onChange={(event) => update({ brightness: Number(event.target.value) })} /></label>
        <label className="block text-[9px] font-medium text-[var(--text-muted)]"><span className="mb-1 flex justify-between"><span>White warmth</span><b>{color.kelvin}K</b></span><input className="w-full accent-[var(--accent)]" type="range" min="2500" max="9000" step="100" aria-label={`${label} colour temperature`} disabled={disabled} value={color.kelvin} onChange={(event) => update({ kelvin: Number(event.target.value) })} /></label>
      </div>
    </section>
  );
}
