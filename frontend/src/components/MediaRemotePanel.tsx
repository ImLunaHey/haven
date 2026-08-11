import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, CirclePower, House, Info, ListRestart, RotateCcw, Volume1, Volume2, VolumeX, Undo2 } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, Value } from "../types";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import MediaPlaybackControl from "./MediaPlaybackControl";

function byKind(device: Device, kind: string) {
  return device.capabilities.find((capability) => capability.kind === kind);
}

export default function MediaRemotePanel({ device }: { device: Device }) {
  const command = useDeviceCommand();
  const remote = byKind(device, "remote_command");
  const playback = byKind(device, "media_state");
  const source = byKind(device, "media_source");
  const volume = byKind(device, "media_volume");
  const power = device.capabilities.find((capability) => capability.kind === "switch" && capability.name.toLowerCase() === "power");
  const options = new Set(remote?.options.map((option) => option.toLowerCase()) ?? []);
  const send = (capability: Capability | undefined, value: Value) => {
    if (capability) command.mutate({ deviceId: device.id, capabilityId: capability.id, value });
  };
  const disabled = command.isPending || !device.available;
  const buttonClass = "grid size-10 place-items-center rounded-xl border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] transition hover:bg-[var(--surface-muted)] hover:text-[var(--text)] disabled:opacity-40";
  const remoteButton = (value: string, label: string, Icon: typeof House) => options.has(value) ? <button aria-label={`${device.name} ${label}`} className={buttonClass} disabled={disabled} onClick={() => send(remote, value)} type="button"><Icon className="size-4" /></button> : <span aria-hidden="true" className="size-10" />;
  const backCommand = options.has("back") ? "back" : options.has("menu") ? "menu" : null;
  const replayCommand = options.has("replay") ? "replay" : options.has("skip_backward") ? "skip_backward" : null;

  return (
    <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label="Media remote control">
      <div className="flex flex-wrap items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-violet-500/10 text-violet-500"><House className="size-5" /></span>
        <div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Media remote</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Direct local control · {String(source?.value ?? "Home")}</p></div>
        {power?.writable && <button aria-label={`${device.name} power ${power.value === true ? "off" : "on"}`} className={`${buttonClass} ${power.value === true ? "text-emerald-500" : ""}`} disabled={disabled} onClick={() => send(power, power.value !== true)} type="button"><CirclePower className="size-4" /></button>}
      </div>
      <div className="grid grid-cols-[minmax(0,1fr)_minmax(170px,240px)] gap-5 p-4 max-sm:grid-cols-1">
        <div className="min-w-0">
          {source && source.options.length > 0 && <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Application<select aria-label={`${device.name} application`} className="min-h-10 w-full rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" disabled={disabled || !source.writable} value={String(source.value ?? "")} onChange={(event) => send(source, event.target.value)}>{source.options.map((option) => <option key={option} value={option}>{option}</option>)}</select></label>}
          {playback && <div className="mt-4"><p className="m-0 mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Playback</p><MediaPlaybackControl capability={playback} deviceName={device.name} disabled={disabled} onChange={(value) => send(playback, value)} /></div>}
          {volume?.writable && <div className="mt-4 flex items-center justify-between gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="text-[9px] font-semibold">Volume</span><DeviceCapabilityControl capability={volume} device={device} /></div>}
          {["volume_down", "mute", "volume_up"].some((option) => options.has(option)) && <div className="mt-4 flex gap-2">{remoteButton("volume_down", "volume down", Volume1)}{remoteButton("mute", "mute", VolumeX)}{remoteButton("volume_up", "volume up", Volume2)}</div>}
        </div>
        <div className="grid grid-cols-3 place-self-center gap-2">
          {remoteButton("home", "home", House)}
          {remoteButton("up", "up", ArrowUp)}
          {remoteButton("info", "info", Info)}
          {remoteButton("left", "left", ArrowLeft)}
          {remoteButton("select", "select", ListRestart)}
          {remoteButton("right", "right", ArrowRight)}
          {backCommand ? remoteButton(backCommand, backCommand === "menu" ? "menu" : "back", Undo2) : <span aria-hidden="true" className="size-10" />}
          {remoteButton("down", "down", ArrowDown)}
          {replayCommand ? remoteButton(replayCommand, replayCommand === "replay" ? "replay" : "skip backward", RotateCcw) : <span aria-hidden="true" className="size-10" />}
        </div>
      </div>
      <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Only controls reported by this device are shown. Every response returns through Haven’s event stream for automations, scenes, and live UI state.</p>
    </section>
  );
}
