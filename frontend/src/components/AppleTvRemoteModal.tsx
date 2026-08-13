import {
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  ChevronUp,
  CirclePower,
  Pause,
  Play,
  Tv,
  Undo2,
  Volume1,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { useEffect } from "react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, Value } from "../types";

function byKind(device: Device, kind: string) {
  return device.capabilities.find((capability) => capability.kind === kind);
}

export default function AppleTvRemoteModal({ device, onClose }: { device: Device; onClose: () => void }) {
  const command = useDeviceCommand();
  const remote = byKind(device, "remote_command");
  const playback = byKind(device, "media_state");
  const power = device.capabilities.find((capability) => capability.kind === "switch" && capability.name.toLowerCase() === "power");
  const options = new Set(remote?.options.map((option) => option.toLowerCase()) ?? []);
  const disabled = command.isPending || !device.available;
  const playing = ["play", "playing", "transitioning"].includes(String(playback?.value).toLowerCase());

  const send = (target: Capability | undefined, value: Value) => {
    if (target) command.mutate({ deviceId: device.id, capabilityId: target.id, value });
  };
  const sendRemote = (value: string) => send(remote, value);
  const supports = (value: string) => options.has(value);
  const backCommand = supports("back") ? "back" : supports("menu") ? "menu" : null;
  const remoteButtonClass = "grid size-12 place-items-center rounded-full border border-white/8 bg-white/7 text-white/85 shadow-sm transition hover:bg-white/14 hover:text-white active:scale-95 disabled:opacity-30";

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-60 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label="Close Apple TV remote" className="absolute inset-0 border-0 bg-black/55 backdrop-blur-sm" onClick={onClose} type="button" />
      <section aria-labelledby="apple-tv-remote-title" aria-modal="true" className="relative z-1 max-h-[94vh] w-full max-w-sm overflow-y-auto rounded-3xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:rounded-b-none" role="dialog">
        <header className="flex items-center gap-3 border-b border-[var(--separator)] px-4 py-3.5">
          <span className={`size-2 rounded-full ${device.available ? "bg-emerald-500" : "bg-amber-500"}`} />
          <div className="min-w-0 flex-1">
            <h2 className="m-0 truncate text-sm font-semibold" id="apple-tv-remote-title">{device.name} remote</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{device.available ? "Connected locally" : "Device unavailable"}</p>
          </div>
          <button aria-label="Close" autoFocus className="grid size-9 place-items-center rounded-full bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
        </header>

        <div className="grid place-items-center bg-[radial-gradient(circle_at_top,color-mix(in_srgb,var(--accent)_12%,transparent),transparent_58%)] px-5 py-6">
          <div className="w-[252px] rounded-[42px] border border-white/10 bg-[#19191b] p-5 shadow-[0_30px_70px_rgba(0,0,0,0.45),inset_0_1px_1px_rgba(255,255,255,0.12)]">
            <div className="mb-5 flex items-center justify-between">
              {power?.writable ? (
                <button aria-label={`${device.name} power ${power.value === true ? "off" : "on"}`} className={remoteButtonClass} disabled={disabled} onClick={() => send(power, power.value !== true)} type="button"><CirclePower className="size-5" /></button>
              ) : <span className="size-12" />}
              {supports("home") ? (
                <button aria-label={`${device.name} TV home`} className={remoteButtonClass} disabled={disabled} onClick={() => sendRemote("home")} type="button"><Tv className="size-5" /></button>
              ) : <span className="size-12" />}
            </div>

            <div className="relative mx-auto size-[202px] rounded-full border border-white/12 bg-[linear-gradient(145deg,#323236,#202023)] shadow-[inset_0_2px_3px_rgba(255,255,255,0.08),0_8px_22px_rgba(0,0,0,0.3)]" aria-label="Navigation pad">
              <button aria-label={`${device.name} up`} className="absolute left-1/2 top-2 grid h-12 w-20 -translate-x-1/2 place-items-center rounded-full text-white/75 hover:bg-white/8 hover:text-white disabled:opacity-25" disabled={disabled || !supports("up")} onClick={() => sendRemote("up")} type="button"><ChevronUp className="size-7" /></button>
              <button aria-label={`${device.name} left`} className="absolute left-2 top-1/2 grid h-20 w-12 -translate-y-1/2 place-items-center rounded-full text-white/75 hover:bg-white/8 hover:text-white disabled:opacity-25" disabled={disabled || !supports("left")} onClick={() => sendRemote("left")} type="button"><ChevronLeft className="size-7" /></button>
              <button aria-label={`${device.name} select`} className="absolute left-1/2 top-1/2 size-[86px] -translate-x-1/2 -translate-y-1/2 rounded-full border border-white/10 bg-white/6 text-[11px] font-semibold text-white/80 shadow-inner transition hover:bg-white/12 hover:text-white active:scale-95 disabled:opacity-25" disabled={disabled || !supports("select")} onClick={() => sendRemote("select")} type="button">OK</button>
              <button aria-label={`${device.name} right`} className="absolute right-2 top-1/2 grid h-20 w-12 -translate-y-1/2 place-items-center rounded-full text-white/75 hover:bg-white/8 hover:text-white disabled:opacity-25" disabled={disabled || !supports("right")} onClick={() => sendRemote("right")} type="button"><ChevronRight className="size-7" /></button>
              <button aria-label={`${device.name} down`} className="absolute bottom-2 left-1/2 grid h-12 w-20 -translate-x-1/2 place-items-center rounded-full text-white/75 hover:bg-white/8 hover:text-white disabled:opacity-25" disabled={disabled || !supports("down")} onClick={() => sendRemote("down")} type="button"><ChevronDown className="size-7" /></button>
            </div>

            <div className="mt-5 grid grid-cols-2 gap-3">
              {backCommand ? <button aria-label={`${device.name} back`} className={remoteButtonClass} disabled={disabled} onClick={() => sendRemote(backCommand)} type="button"><Undo2 className="size-5" /></button> : <span className="size-12" />}
              {supports("play_pause") ? (
                <button aria-label={`${device.name} play pause`} className={remoteButtonClass} disabled={disabled} onClick={() => sendRemote("play_pause")} type="button">{playing ? <Pause className="size-5 fill-current" /> : <Play className="size-5 fill-current" />}</button>
              ) : playback?.writable ? (
                <button aria-label={`${playing ? "Pause" : "Play"} ${device.name}`} className={remoteButtonClass} disabled={disabled} onClick={() => send(playback, playing ? "pause" : "play")} type="button">{playing ? <Pause className="size-5 fill-current" /> : <Play className="size-5 fill-current" />}</button>
              ) : <span className="size-12" />}
            </div>

            <div className="mt-5 overflow-hidden rounded-2xl border border-white/10 bg-white/6">
              <div className="grid grid-cols-2 divide-x divide-white/10">
                <button aria-label={`${device.name} volume down`} className="grid h-12 place-items-center text-white/80 hover:bg-white/8 disabled:opacity-25" disabled={disabled || !supports("volume_down")} onClick={() => sendRemote("volume_down")} type="button"><Volume1 className="size-5" /></button>
                <button aria-label={`${device.name} volume up`} className="grid h-12 place-items-center text-white/80 hover:bg-white/8 disabled:opacity-25" disabled={disabled || !supports("volume_up")} onClick={() => sendRemote("volume_up")} type="button"><Volume2 className="size-5" /></button>
              </div>
              {supports("mute") && <button aria-label={`${device.name} mute`} className="grid h-10 w-full place-items-center border-t border-white/10 text-white/65 hover:bg-white/8" disabled={disabled} onClick={() => sendRemote("mute")} type="button"><VolumeX className="size-4" /></button>}
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
