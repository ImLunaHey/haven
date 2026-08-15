import { CalendarRange, CirclePlay, HardDrive, LoaderCircle, Radio, Square } from "lucide-react";
import { useState } from "react";
import { useReolinkCameraDetailsQuery } from "../queries/useReolinkCameraDetailsQuery";

export default function ReolinkCameraPanel({ cameraId }: { cameraId: string }) {
  const details = useReolinkCameraDetailsQuery(cameraId);
  const [activeRecording, setActiveRecording] = useState<string | null>(null);
  const camera = details.data;

  if (details.isPending) return <section className="mt-3 flex min-h-24 items-center justify-center gap-2 rounded-lg border border-[var(--separator)] text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-4 animate-spin" />Reading Reolink services…</section>;
  if (details.isError || !camera) return <section className="mt-3 rounded-lg border border-[var(--separator)] bg-[var(--danger-soft)] p-4 text-[10px] text-[var(--danger)]" role="alert">Reolink services are temporarily unavailable. Live view will reconnect independently.</section>;

  return <section aria-labelledby="reolink-services-title" className="mt-3 overflow-hidden rounded-lg border border-[var(--separator)]">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-9 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><HardDrive className="size-4" /></span><span className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold" id="reolink-services-title">Local Reolink services</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Live media, renewable events, and retained recordings stay on your network.</p></span><span className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[8px] font-semibold ${camera.event_connected ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}><Radio className="size-3" />{camera.events_supported ? camera.event_connected ? "Events live" : "Events reconnecting" : "Event service unavailable"}</span></header>
    <section aria-labelledby="reolink-recordings-title" className="p-4">
      <div className="flex items-center gap-3"><CalendarRange className="size-4 text-[var(--accent)]" /><span className="min-w-0 flex-1"><h4 className="m-0 text-[10px] font-semibold" id="reolink-recordings-title">Recent camera recordings</h4><p className="m-0 mt-0.5 text-[8px] text-[var(--text-muted)]">Up to 200 clips reported by this camera channel over the last seven days.</p></span>{!camera.recording_search_complete && <span className="text-[8px] font-semibold text-[var(--warning)]">Partial results</span>}</div>
      {camera.recordings.length === 0 ? <div className="mt-3 rounded-lg bg-[var(--surface-muted)] p-4 text-center"><b className="text-[10px]">No retained recordings</b><p className="m-0 mt-1 text-[8px] text-[var(--text-muted)]">This channel did not report clips in the recent archive window.</p></div> : <div className="mt-3 grid grid-cols-2 gap-3 max-md:grid-cols-1">{camera.recordings.map((recording) => {
        const replaying = activeRecording === recording.id;
        const started = new Date(recording.started_at);
        const ended = new Date(recording.ended_at);
        const duration = Math.max(0, Math.round((ended.getTime() - started.getTime()) / 1_000));
        const dimensions = recording.width && recording.height ? `${recording.width}×${recording.height}` : null;
        return <article className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3" key={recording.id}>
          <div className="flex items-start gap-3"><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{started.toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</b><small className="mt-0.5 block text-[8px] text-[var(--text-muted)]">{duration}s{dimensions ? ` · ${dimensions}` : ""}{recording.size_bytes ? ` · ${formatSize(recording.size_bytes)}` : ""}</small></span><span className="rounded-full bg-[var(--surface)] px-2 py-0.5 text-[8px] font-semibold capitalize text-[var(--text-muted)]">{recording.stream}</span></div>
          {replaying && <video aria-label={`${started.toLocaleString()} recorded replay`} className="mt-3 aspect-video w-full rounded-lg bg-black object-contain" controls playsInline preload="metadata" src={`/api/cameras/${encodeURIComponent(cameraId)}/reolink/recordings/${encodeURIComponent(recording.id)}`} />}
          <button aria-label={`${replaying ? "Stop" : "Replay"} recording from ${started.toLocaleString()}`} className={`mt-3 inline-flex min-h-9 w-full items-center justify-center gap-2 rounded-lg text-[9px] font-semibold ${replaying ? "bg-[var(--surface)] text-[var(--text)]" : "bg-[var(--accent)] text-white"}`} onClick={() => setActiveRecording((active) => active === recording.id ? null : recording.id)} type="button">{replaying ? <Square className="size-3" /> : <CirclePlay className="size-3" />}{replaying ? "Stop replay" : "Replay recording"}</button>
        </article>;
      })}</div>}
    </section>
  </section>;
}

function formatSize(bytes: number) {
  if (bytes < 1_048_576) return `${Math.max(1, Math.round(bytes / 1_024))} KiB`;
  return `${(bytes / 1_048_576).toFixed(1)} MiB`;
}
