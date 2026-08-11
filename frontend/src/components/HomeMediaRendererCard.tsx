import { MonitorSpeaker, Volume2 } from "lucide-react";
import type { Device } from "../types";
import DeviceCapabilityControl from "./DeviceCapabilityControl";

export default function HomeMediaRendererCard({ device }: { device: Device }) {
  const playback = device.capabilities.find((capability) => capability.kind === "media_state");
  const position = device.capabilities.find((capability) => capability.kind === "media_position" && typeof capability.value === "number");
  const duration = device.capabilities.find((capability) => capability.kind === "duration" && typeof capability.value === "number");
  const source = device.capabilities.find((capability) => capability.kind === "media_source" && typeof capability.value === "string");
  const title = device.capabilities.find((capability) => capability.kind === "media_title" && typeof capability.value === "string");
  const artist = device.capabilities.find((capability) => capability.kind === "media_artist" && typeof capability.value === "string");
  const album = device.capabilities.find((capability) => capability.kind === "media_album" && typeof capability.value === "string");
  const controls = device.capabilities.filter((capability) => capability.writable && ["media_state", "media_volume", "media_muted"].includes(capability.kind));
  const progress = typeof position?.value === "number" && typeof duration?.value === "number" && duration.value > 0 ? Math.min(100, position.value / duration.value * 100) : 0;
  return <article className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm">
    <div className="flex items-start gap-3"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><MonitorSpeaker className="size-4.5" /></span><div className="min-w-0 flex-1"><div className="flex items-center justify-between gap-2"><h3 className="m-0 truncate text-sm font-semibold">{device.name}</h3><span className={`text-[9px] font-medium ${device.available ? "text-emerald-500" : "text-[var(--text-muted)]"}`}>{device.available ? String(playback?.value ?? "ready").replaceAll("_", " ") : "unavailable"}</span></div><p className="m-0 mt-1 truncate text-[9px] text-[var(--text-muted)]">{source?.value ? sourceLabel(String(source.value)) : `${device.metadata.manufacturer ?? "Local"} ${device.metadata.model ?? "media renderer"}`}</p></div></div>
    {title && <div className="mt-4 min-w-0 rounded-lg bg-[var(--surface-muted)] p-3"><strong className="block truncate text-xs">{String(title.value)}</strong><span className="mt-1 block truncate text-[9px] text-[var(--text-muted)]">{[artist?.value, album?.value].filter(Boolean).map(String).join(" · ") || (source?.value ? String(source.value) : "Now playing")}</span></div>}
    {progress > 0 && <div className="mt-4 h-1 overflow-hidden rounded-full bg-[var(--surface-muted)]"><i className="block h-full rounded-full bg-[var(--accent)]" style={{ width: `${progress}%` }} /></div>}
    <div className="mt-4 flex flex-wrap items-center gap-2 border-t border-[var(--separator)] pt-3"><Volume2 className="size-3.5 text-[var(--text-muted)]" />{controls.map((capability) => <DeviceCapabilityControl capability={capability} device={device} key={capability.id} />)}</div>
  </article>;
}

function sourceLabel(value: string) {
  try {
    const url = new URL(value);
    return `${url.hostname}${url.pathname === "/" ? "" : url.pathname}`;
  } catch {
    return value;
  }
}
