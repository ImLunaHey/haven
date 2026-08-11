import { Vibrate } from "lucide-react";
import type { ButtonConfiguration } from "../types";
import ButtonBacklightColorEditor from "./ButtonBacklightColorEditor";

const hapticPresets = [
  { label: "Off", value: 0 },
  { label: "Subtle", value: 40 },
  { label: "Standard", value: 80 },
  { label: "Strong", value: 160 },
] as const;

export default function ButtonConfigurationValueEditor({
  configuration,
  disabled = false,
  onChange,
}: {
  configuration: ButtonConfiguration;
  disabled?: boolean;
  onChange: (configuration: ButtonConfiguration) => void;
}) {
  const setHaptics = (haptic_duration_ms: number) => onChange({ ...configuration, haptic_duration_ms });
  return (
    <div className="min-w-0 space-y-4" aria-label="Button configuration editor">
      <section className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
        <div className="mb-3 flex items-center gap-2"><Vibrate className="size-4 text-[var(--accent)]" /><div className="min-w-0 flex-1"><strong className="block text-[11px]">Press feedback</strong><span className="text-[9px] text-[var(--text-muted)]">Haptic pulse after a physical button press</span></div><b className="text-[10px]">{configuration.haptic_duration_ms ? `${configuration.haptic_duration_ms}ms` : "Off"}</b></div>
        <div className="mb-3 flex flex-wrap gap-2" role="group" aria-label="Haptic preset">
          {hapticPresets.map((preset) => <button key={preset.value} type="button" disabled={disabled} aria-pressed={configuration.haptic_duration_ms === preset.value} onClick={() => setHaptics(preset.value)} className={`min-h-8 rounded-lg border px-3 text-[9px] font-semibold transition ${configuration.haptic_duration_ms === preset.value ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent)]" : "border-[var(--separator)] bg-[var(--surface)] hover:bg-[var(--surface-muted)]"}`}>{preset.label}</button>)}
        </div>
        <input className="w-full accent-[var(--accent)]" type="range" min="0" max="500" step="10" aria-label="Haptic duration" disabled={disabled} value={configuration.haptic_duration_ms} onChange={(event) => setHaptics(Number(event.target.value))} />
      </section>
      <div className="grid min-w-0 gap-3 sm:grid-cols-2">
        <ButtonBacklightColorEditor label="On" color={configuration.backlight_on_color} disabled={disabled} onChange={(backlight_on_color) => onChange({ ...configuration, backlight_on_color })} />
        <ButtonBacklightColorEditor label="Off" color={configuration.backlight_off_color} disabled={disabled} onChange={(backlight_off_color) => onChange({ ...configuration, backlight_off_color })} />
      </div>
    </div>
  );
}
