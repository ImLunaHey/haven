import { Pause, Play, SkipBack, SkipForward, Square } from "lucide-react";
import type { Capability } from "../types";

export default function MediaPlaybackControl({ capability, deviceName, disabled, onChange }: { capability: Capability; deviceName: string; disabled: boolean; onChange: (value: string) => void }) {
  const playing = ["play", "playing", "transitioning"].includes(String(capability.value).toLowerCase());
  const supported = new Set(capability.options ?? []);
  const supports = (command: string) => supported.size === 0 || supported.has(command);
  const buttonClass = "grid size-8 shrink-0 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] disabled:opacity-40";
  return <div className="flex items-center gap-1" aria-label={`${deviceName} playback controls`}>
    <button aria-label={`${deviceName} previous`} className={buttonClass} disabled={disabled || !supports("previous")} onClick={() => onChange("previous")} type="button"><SkipBack className="size-3.5" /></button>
    <button aria-label={`${deviceName} ${playing ? "pause" : "play"}`} className={`${buttonClass} bg-[var(--accent)]! text-white!`} disabled={disabled || !supports(playing ? "pause" : "play")} onClick={() => onChange(playing ? "pause" : "play")} type="button">{playing ? <Pause className="size-3.5" /> : <Play className="size-3.5" />}</button>
    <button aria-label={`${deviceName} stop`} className={buttonClass} disabled={disabled || !supports("stop")} onClick={() => onChange("stop")} type="button"><Square className="size-3" /></button>
    <button aria-label={`${deviceName} next`} className={buttonClass} disabled={disabled || !supports("next")} onClick={() => onChange("next")} type="button"><SkipForward className="size-3.5" /></button>
  </div>;
}
