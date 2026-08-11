import { Brain, ChevronRight, CircleDot, Mic, Network, Zap } from "lucide-react";
import type { CameraDevice } from "../types";
import CameraLivePreview from "./CameraLivePreview";

export default function CameraCard({ camera, onOpen }: { camera: CameraDevice; onOpen: () => void }) {
  const channel = camera.channels[0];
  const isGeneric = camera.integration === "generic_camera";
  const snapshotIntervalMs = channel && channel.fps > 0 ? Math.max(1_000, Math.round(1_000 / channel.fps)) : 5_000;
  return (
    <article role="button" tabIndex={0} aria-label={`Open ${camera.name} details`} onClick={onOpen} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") onOpen(); }} className="group cursor-pointer overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm outline-none transition hover:-translate-y-0.5 hover:shadow-md focus-visible:ring-2 focus-visible:ring-[var(--accent)]">
      <div className="aspect-video"><CameraLivePreview cameraId={camera.id} cameraName={camera.name} online={camera.online} streamUrl={camera.live_stream_url} intervalMs={snapshotIntervalMs} width={640} height={360} /></div>
      <div className="p-4">
        <div className="flex items-start gap-3"><div className="min-w-0 flex-1"><h3 className="m-0 truncate text-sm font-semibold capitalize">{camera.name}</h3><p className="m-0 mt-0.5 truncate text-[10px] text-[var(--text-muted)]">{camera.model}{camera.connected_to ? ` · ${camera.connected_to}` : ""}</p></div><span className={`mt-0.5 inline-flex items-center gap-1 text-[9px] font-medium ${camera.online ? "text-emerald-500" : "text-amber-500"}`}><i className={`size-1.5 rounded-full ${camera.online ? "bg-emerald-500" : "bg-amber-500"}`} />{camera.online ? "Online" : "Unavailable"}</span><ChevronRight className="size-4 text-[var(--text-muted)] transition group-hover:translate-x-0.5" /></div>
        <div className="mt-4 grid grid-cols-4 gap-2 border-t border-[var(--separator)] pt-3 text-[9px] text-[var(--text-muted)]">
          <span className="flex items-center gap-1"><CircleDot className="size-3" />{isGeneric ? camera.live_stream_url ? "Live" : "Snapshot" : camera.recording ? "Recording" : "Standby"}</span>
          <span className="flex items-center gap-1"><Brain className="size-3" />{isGeneric ? "Direct" : camera.has_smart_detect ? "Smart" : "Motion"}</span>
          <span className="flex items-center gap-1"><Mic className="size-3" />{camera.microphone_enabled ? "Audio" : "Muted"}</span>
          <span className="flex items-center justify-end gap-1">{camera.poe_power_w != null ? <><Zap className="size-3" />{camera.poe_power_w.toFixed(1)} W</> : channel ? <><Network className="size-3" />{channel.height}p</> : "—"}</span>
        </div>
      </div>
    </article>
  );
}
