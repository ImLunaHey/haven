import { Aperture, Droplets, Focus, Moon, Sparkles, Sun, WandSparkles } from "lucide-react";
import type { OnvifImagingInfo, OnvifImagingInput, OnvifInfraredMode } from "../types";
import { useOnvifImagingControl } from "../queries/useOnvifImagingControl";
import OnvifImagingSlider from "./OnvifImagingSlider";

type Props = { cameraId: string; imaging: OnvifImagingInfo };

const infraredModes = [
  ["auto", "Automatic", Sparkles],
  ["day", "Day", Sun],
  ["night", "Night", Moon],
] as const;

export default function OnvifImagingControls({ cameraId, imaging }: Props) {
  const control = useOnvifImagingControl(cameraId);
  const sliders = [
    ["Brightness", "brightness", imaging.brightness],
    ["Contrast", "contrast", imaging.contrast],
    ["Colour", "color_saturation", imaging.color_saturation],
    ["Sharpness", "sharpness", imaging.sharpness],
  ] as const;
  const update = (input: OnvifImagingInput) => control.mutate(input);
  const supportedInfraredModes = new Set(imaging.infrared_modes);

  return <div className="border-t border-[var(--separator)] p-4">
    <div className="flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--accent)]"><Aperture className="size-4" /></span><div className="min-w-0"><h4 className="m-0 text-[10px] font-semibold">Image and lens</h4><p className="m-0 mt-1 text-[8px] leading-relaxed text-[var(--text-muted)]">Only controls and ranges advertised by this camera are shown. Changes are persisted by the camera itself.</p></div></div>
    <div className="mt-3 grid grid-cols-2 gap-3 max-sm:grid-cols-1">{sliders.map(([label, setting, range]) => range && <OnvifImagingSlider disabled={control.isPending} key={setting} label={label} onCommit={(value) => update({ setting, value })} range={range} />)}</div>
    <div className="mt-3 grid grid-cols-3 gap-3 max-md:grid-cols-1">
      {imaging.infrared_mode && imaging.infrared_modes.length > 0 && <section className="rounded-lg bg-[var(--surface-muted)] p-3"><h5 className="m-0 flex items-center gap-1.5 text-[9px] font-semibold"><Moon className="size-3.5 text-[var(--accent)]" />Infrared mode</h5><div className="mt-2 grid grid-cols-3 gap-1 rounded-lg bg-[var(--surface)] p-1">{infraredModes.filter(([mode]) => supportedInfraredModes.has(mode)).map(([mode, label, Icon]) => <button aria-pressed={imaging.infrared_mode === mode} className={`grid min-h-12 place-items-center gap-1 rounded-md px-2 text-[8px] font-medium transition ${imaging.infrared_mode === mode ? "bg-[var(--accent)] text-white" : "text-[var(--text-muted)] hover:text-[var(--text)]"}`} disabled={control.isPending} key={mode} onClick={() => update({ setting: "infrared_mode", mode: mode as OnvifInfraredMode })} type="button"><Icon className="size-3.5" />{label}</button>)}</div></section>}
      {imaging.autofocus_enabled != null && <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Focus className="size-3.5" /></span><span className="min-w-0 flex-1"><b className="block text-[9px]">Autofocus</b><small className="text-[8px] text-[var(--text-muted)]">Keep the lens focused automatically</small></span><input aria-label="Autofocus" checked={imaging.autofocus_enabled} className="peer sr-only" disabled={!imaging.autofocus_supported || control.isPending} onChange={(event) => update({ setting: "autofocus", enabled: event.target.checked })} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-disabled:opacity-40 after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>}
      {imaging.wiper_active != null && <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Droplets className="size-3.5" /></span><span className="min-w-0 flex-1"><b className="block text-[9px]">Lens wiper</b><small className="text-[8px] text-[var(--text-muted)]">Clear water from the camera lens</small></span><input aria-label="Lens wiper" checked={imaging.wiper_active} className="peer sr-only" disabled={control.isPending} onChange={(event) => update({ setting: "wiper", enabled: event.target.checked })} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-disabled:opacity-40 after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>}
    </div>
    {control.isPending && <p className="m-0 mt-3 flex items-center gap-1.5 text-[8px] text-[var(--text-muted)]"><WandSparkles className="size-3" />Applying the camera's authoritative setting…</p>}
    {control.isError && <p className="m-0 mt-3 rounded-lg bg-[var(--danger-soft)] p-3 text-[9px] text-[var(--danger)]" role="alert">The camera rejected that image or lens setting. Haven kept the last confirmed state.</p>}
  </div>;
}
