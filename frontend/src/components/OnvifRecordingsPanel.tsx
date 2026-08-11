import { Archive, CalendarRange, CirclePlay, MapPin, Square } from "lucide-react";
import { useState } from "react";
import type { OnvifRecordingInfo } from "../types";
import { recordingDate, recordingRetention, recordingStatusLabel, recordingTrackLabel } from "../utils/onvifRecording";

export default function OnvifRecordingsPanel({ cameraId, recordings, replaySupported, searchComplete }: { cameraId: string; recordings: OnvifRecordingInfo[]; replaySupported: boolean; searchComplete: boolean }) {
  const [activeReplay, setActiveReplay] = useState<string | null>(null);
  const [replayFailed, setReplayFailed] = useState(false);
  const toggleReplay = (recordingId: string) => {
    setReplayFailed(false);
    setActiveReplay((active) => active === recordingId ? null : recordingId);
  };
  return (
    <section aria-labelledby="onvif-recordings-title" className="border-t border-[var(--separator)] p-4">
      <header className="flex items-center gap-3">
        <span className="grid size-9 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--accent)]"><Archive className="size-4" /></span>
        <span className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold" id="onvif-recordings-title">Camera recordings</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Archive status and coverage reported directly by the camera.</p></span>
        {!searchComplete && <span className="rounded-full bg-[var(--warning-soft)] px-2.5 py-1 text-[8px] font-semibold text-[var(--warning)]">Partial results</span>}
      </header>
      {recordings.length === 0 ? <div className="mt-3 rounded-lg bg-[var(--surface-muted)] p-4 text-center"><b className="text-[10px]">No retained recordings</b><p className="m-0 mt-1 text-[8px] leading-relaxed text-[var(--text-muted)]">The camera exposes recording services but currently reports an empty archive.</p></div> : <div className="mt-3 grid grid-cols-2 gap-3 max-md:grid-cols-1">{recordings.map((recording) => {
        const earliest = recordingDate(recording.earliest_recording);
        const latest = recordingDate(recording.latest_recording);
        const retention = recordingRetention(recording.maximum_retention_time);
        const replaying = activeReplay === recording.id;
        return <article className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3" key={recording.id}><div className="flex items-start gap-3"><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{recording.name}</b>{(recording.location || recording.description) && <small className="mt-0.5 flex items-center gap-1 truncate text-[8px] text-[var(--text-muted)]">{recording.location && <MapPin className="size-2.5 shrink-0" />}{recording.location ?? recording.description}</small>}</span><span className={`shrink-0 rounded-full px-2 py-0.5 text-[8px] font-semibold ${recording.status === "recording" ? "bg-[var(--danger-soft)] text-[var(--danger)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}>{recordingStatusLabel(recording.status)}</span></div>{replaying && <div className="relative mt-3 aspect-video overflow-hidden rounded-lg bg-black">{replayFailed ? <div className="grid h-full place-items-center p-4 text-center text-[9px] text-zinc-400">The camera could not start this replay. Live view remains available.</div> : <img alt={`${recording.name} recorded replay`} className="h-full w-full object-contain" onError={() => setReplayFailed(true)} src={`/api/cameras/${encodeURIComponent(cameraId)}/onvif/recordings/${encodeURIComponent(recording.id)}/stream`} />}</div>}{(earliest || latest) && <p className="mb-0 mt-3 flex items-start gap-1.5 text-[8px] leading-relaxed text-[var(--text-muted)]"><CalendarRange className="mt-0.5 size-3 shrink-0" /><span>{earliest ?? "Unknown start"}<br />to {latest ?? "now"}</span></p>}<div className="mt-3 flex flex-wrap gap-1.5">{recording.tracks.map((track, trackIndex) => <span className="rounded-md border border-[var(--separator)] bg-[var(--surface)] px-2 py-1 text-[8px] font-medium" key={`${track.kind}-${trackIndex}`} title={track.description ?? undefined}>{recordingTrackLabel(track.kind)}</span>)}{retention && <span className="rounded-md bg-[var(--accent-soft)] px-2 py-1 text-[8px] font-medium text-[var(--accent)]">Keep {retention.toLowerCase()}</span>}</div>{replaySupported && <button aria-label={`${replaying ? "Stop" : "Replay"} ${recording.name}`} className={`mt-3 inline-flex min-h-9 w-full items-center justify-center gap-2 rounded-lg text-[9px] font-semibold ${replaying ? "bg-[var(--surface)] text-[var(--text)]" : "bg-[var(--accent)] text-white"}`} onClick={() => toggleReplay(recording.id)} type="button">{replaying ? <Square className="size-3" /> : <CirclePlay className="size-3" />}{replaying ? "Stop replay" : "Replay recording"}</button>}</article>;
      })}</div>}
    </section>
  );
}
