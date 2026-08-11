import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, CirclePower, House, Info, RotateCcw, Volume1, Volume2, VolumeX, Undo2 } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, Value } from "../types";
import MediaPlaybackControl from "./MediaPlaybackControl";

function byKind(device: Device, kind: string) {
  return device.capabilities.find((capability) => capability.kind === kind);
}

export default function RokuRemotePanel({ device }: { device: Device }) {
  const command = useDeviceCommand();
  const remote = byKind(device, "remote_command");
  const playback = byKind(device, "media_state");
  const source = byKind(device, "media_source");
  const power = device.capabilities.find((capability) => capability.name.toLowerCase() === "power");
  const volume = device.capabilities.some((capability) => capability.name.toLowerCase() === "volume buttons");
  const send = (capability: Capability | undefined, value: Value) => {
    if (capability) command.mutate({ deviceId: device.id, capabilityId: capability.id, value });
  };
  const disabled = command.isPending || !device.available;
  const buttonClass = "grid size-10 place-items-center rounded-xl border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] transition hover:bg-[var(--surface-muted)] hover:text-[var(--text)] disabled:opacity-40";

  return <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label="Roku remote control">
    <div className="flex flex-wrap items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-violet-500/10 text-violet-500"><House className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Roku remote</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Direct local control · {String(source?.value ?? "Home")}</p></div>{power?.writable && <button aria-label={`${device.name} power ${power.value === true ? "off" : "on"}`} className={`${buttonClass} ${power.value === true ? "text-emerald-500" : ""}`} disabled={disabled} onClick={() => send(power, power.value !== true)} type="button"><CirclePower className="size-4" /></button>}</div>
    <div className="grid grid-cols-[minmax(0,1fr)_minmax(170px,240px)] gap-5 p-4 max-sm:grid-cols-1">
      <div className="min-w-0"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Application<select aria-label={`${device.name} application`} className="min-h-10 w-full rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" disabled={disabled} value={String(source?.value ?? "Home")} onChange={(event) => send(source, event.target.value)}>{source?.options.map((option) => <option key={option} value={option}>{option}</option>)}</select></label>{playback && <div className="mt-4"><p className="m-0 mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Playback</p><MediaPlaybackControl capability={playback} deviceName={device.name} disabled={disabled} onChange={(value) => send(playback, value)} /></div>}{volume && <div className="mt-4 flex gap-2"><button aria-label={`${device.name} volume down`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "volume_down")} type="button"><Volume1 className="size-4" /></button><button aria-label={`${device.name} mute`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "mute")} type="button"><VolumeX className="size-4" /></button><button aria-label={`${device.name} volume up`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "volume_up")} type="button"><Volume2 className="size-4" /></button></div>}</div>
      <div className="grid grid-cols-3 place-self-center gap-2"><button aria-label={`${device.name} home`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "home")} type="button"><House className="size-4" /></button><button aria-label={`${device.name} up`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "up")} type="button"><ArrowUp className="size-4" /></button><button aria-label={`${device.name} info`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "info")} type="button"><Info className="size-4" /></button><button aria-label={`${device.name} left`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "left")} type="button"><ArrowLeft className="size-4" /></button><button aria-label={`${device.name} select`} className="grid size-10 place-items-center rounded-full bg-[var(--accent)] text-[10px] font-semibold text-white shadow-sm disabled:opacity-40" disabled={disabled} onClick={() => send(remote, "select")} type="button">OK</button><button aria-label={`${device.name} right`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "right")} type="button"><ArrowRight className="size-4" /></button><button aria-label={`${device.name} back`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "back")} type="button"><Undo2 className="size-4" /></button><button aria-label={`${device.name} down`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "down")} type="button"><ArrowDown className="size-4" /></button><button aria-label={`${device.name} replay`} className={buttonClass} disabled={disabled} onClick={() => send(remote, "replay")} type="button"><RotateCcw className="size-4" /></button></div>
    </div>
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Playback, power, and active-app changes return through Haven’s event stream and can trigger scenes or automations.</p>
  </section>;
}
