import { Clock, Radio, Video, X } from "lucide-react";
import { useEffect } from "react";
import type { CameraEvent } from "../types";

export default function CameraEventModal({ event, onClose }: { event: CameraEvent; onClose: () => void }) {
  useEffect(() => {
    const closeOnEscape = (keyboardEvent: KeyboardEvent) => { if (keyboardEvent.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  const title = event.detections.length ? event.detections.map((value) => value.replaceAll("_", " ")).join(" and ") : event.kind.replaceAll("_", " ");
  const thumbnail = event.has_thumbnail ? `/api/camera-events/${event.id}/thumbnail?width=1280&height=720` : undefined;
  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-[720px]:items-end max-[720px]:p-0" role="presentation">
      <button type="button" className="absolute inset-0 border-0 bg-black/55 backdrop-blur-[2px]" aria-label="Close camera event" onClick={onClose} />
      <section className="relative z-1 max-h-[92vh] w-full max-w-3xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:max-h-[94vh] max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="camera-event-title">
        <header className="flex items-center gap-3 border-b border-[var(--separator)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Radio className="size-5" /></span><div className="min-w-0 flex-1"><h2 id="camera-event-title" className="m-0 truncate text-base font-semibold capitalize">{title}</h2><p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{event.camera_name ?? "Protect system"}</p></div><button type="button" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button></header>
        <div className="p-4">
          {event.has_clip ? <video className="aspect-video w-full rounded-lg bg-black object-contain" controls playsInline poster={thumbnail} preload="metadata" src={`/api/camera-events/${event.id}/clip`} /> : event.has_thumbnail ? <img className="aspect-video w-full rounded-lg bg-black object-contain" src={thumbnail} alt={`${event.camera_name ?? "Camera"} event`} /> : <div className="grid aspect-video place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]"><div className="text-center"><Video className="mx-auto size-6" /><p className="mb-0 mt-2 text-xs">No recording was retained for this event.</p></div></div>}
          <dl className="mt-4 grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] max-sm:grid-cols-1"><div className="p-4"><dt className="text-[9px] text-[var(--text-muted)]">Started</dt><dd className="mt-1 flex items-center gap-1 text-xs font-medium"><Clock className="size-3" />{new Date(event.started_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</dd></div><div className="border-x border-[var(--separator)] p-4 max-sm:border-x-0 max-sm:border-y"><dt className="text-[9px] text-[var(--text-muted)]">Confidence</dt><dd className="mt-1 text-xs font-medium">{event.score != null ? `${Math.round(event.score)}%` : "Not scored"}</dd></div><div className="p-4"><dt className="text-[9px] text-[var(--text-muted)]">Source</dt><dd className="mt-1 text-xs font-medium capitalize">{event.kind.replaceAll("_", " ")}</dd></div></dl>
        </div>
      </section>
    </div>
  );
}
