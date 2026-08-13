import { ChevronRight, CirclePower, Pause, Play } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device } from "../types";

function capability(device: Device, kind: string, name?: string) {
  return device.capabilities.find((item) => item.kind === kind && (!name || item.name.toLowerCase() === name));
}

function isPlaying(playback: Capability | undefined) {
  return ["play", "playing", "transitioning"].includes(String(playback?.value).toLowerCase());
}

export default function AppleTvInlineControls({ device, onOpenRemote }: { device: Device; onOpenRemote: () => void }) {
  const command = useDeviceCommand();
  const power = capability(device, "switch", "power");
  const playback = capability(device, "media_state");
  const playing = isPlaying(playback);
  const poweredOn = power?.value !== false;
  const disabled = command.isPending || !device.available;
  const send = (target: Capability, value: Capability["value"]) => command.mutate({ deviceId: device.id, capabilityId: target.id, value });
  const buttonClass = "grid size-9 shrink-0 place-items-center rounded-xl border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] transition hover:border-[var(--separator-strong)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)] disabled:opacity-35";

  return (
    <div className="flex shrink-0 items-center gap-1.5" aria-label={`${device.name} quick controls`}>
      {power?.writable && (
        <button aria-label={`${device.name} power ${poweredOn ? "off" : "on"}`} className={`${buttonClass} ${poweredOn ? "text-[var(--text)]" : ""}`} disabled={disabled} onClick={() => send(power, !poweredOn)} type="button"><CirclePower className="size-4.5" /></button>
      )}
      {playback?.writable && poweredOn && (
        <button aria-label={`${playing ? "Pause" : "Play"} ${device.name}`} className={`${buttonClass} ${playing ? "border-[var(--accent)] bg-[var(--accent)] text-white hover:bg-[var(--accent)] hover:text-white" : ""}`} disabled={disabled} onClick={() => send(playback, playing ? "pause" : "play")} type="button">{playing ? <Pause className="size-4 fill-current" /> : <Play className="size-4 fill-current" />}</button>
      )}
      <button aria-label={`Open ${device.name} remote`} className="ml-1 inline-flex min-h-9 items-center gap-1 rounded-lg px-2 text-[10px] font-semibold text-[var(--text-muted)] transition hover:bg-[var(--surface-muted)] hover:text-[var(--text)]" onClick={onOpenRemote} type="button">Remote<ChevronRight className="size-3.5" /></button>
    </div>
  );
}
