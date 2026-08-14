import { BellRing, Cctv, CircleDot, CloudCog, PawPrint, Package, PersonStanding, Radio, Video, WifiOff } from "lucide-react";
import { useState } from "react";
import type { CameraEvent } from "../types";

function eventLabel(event: CameraEvent) {
  if (event.detections.length) return event.detections.map((value) => value.replaceAll("_", " ")).join(" and ");
  return event.kind.replaceAll("_", " ");
}

function eventIcon(event: CameraEvent) {
  if (event.detections.includes("person")) return PersonStanding;
  if (event.detections.includes("animal")) return PawPrint;
  if (event.detections.includes("package")) return Package;
  if (event.kind === "doorbell") return BellRing;
  if (event.kind === "motion") return CircleDot;
  if (event.kind === "smart_detection") return Radio;
  if (event.kind === "camera_disconnected") return WifiOff;
  if (event.kind === "camera_update") return CloudCog;
  return Cctv;
}

export default function CameraEventTimeline({ events, loading, onSelect }: { events: CameraEvent[]; loading: boolean; onSelect: (event: CameraEvent) => void }) {
  const [filter, setFilter] = useState<"all" | "detections" | "system">("all");
  const visible = events.filter((event) => filter === "all" || (filter === "detections" ? event.kind === "motion" || event.kind === "smart_detection" || event.kind === "doorbell" : event.kind !== "motion" && event.kind !== "smart_detection" && event.kind !== "doorbell"));
  return (
    <section className="mt-6 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]">
      <header className="flex items-center justify-between gap-4 border-b border-[var(--separator)] p-4">
        <div><h2 className="m-0 text-sm font-semibold">Camera activity</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Detections and camera health arrive from supported local integrations.</p></div>
        <div className="flex rounded-md bg-[var(--surface-muted)] p-0.5" aria-label="Camera event filter">
          {(["all", "detections", "system"] as const).map((value) => <button key={value} type="button" aria-pressed={filter === value} onClick={() => setFilter(value)} className={`rounded px-2.5 py-1 text-[9px] font-medium capitalize ${filter === value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)]"}`}>{value}</button>)}
        </div>
      </header>
      {loading ? <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s] my-8" aria-label="Loading camera activity"><span /><span /><span /></div> : visible.length ? <div className="divide-y divide-[var(--separator)]">{visible.map((event) => { const Icon = eventIcon(event); return <button key={event.id} type="button" onClick={() => onSelect(event)} className="grid w-full grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-0 bg-transparent p-4 text-left transition hover:bg-[var(--surface-muted)]"><span className="grid size-9 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><Icon className="size-4" /></span><span className="min-w-0"><strong className="block truncate text-xs capitalize">{eventLabel(event)}</strong><small className="mt-0.5 block truncate text-[9px] text-[var(--text-muted)]">{event.camera_name ?? "Protect system"}{event.score != null ? ` · ${Math.round(event.score)}% confidence` : ""}</small></span><span className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]">{event.has_clip && <Video className="size-3" />}<time dateTime={event.started_at}>{new Date(event.started_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</time></span></button>; })}</div> : <div className="p-8 text-center"><Cctv className="mx-auto size-5 text-[var(--text-muted)]" /><h3 className="mb-1 mt-3 text-xs">No matching activity</h3><p className="m-0 text-[10px] text-[var(--text-muted)]">New detections and health events will appear automatically.</p></div>}
    </section>
  );
}
