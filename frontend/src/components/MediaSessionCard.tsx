import { CirclePause, CirclePlay, Monitor, User } from "lucide-react";
import type { MediaSession } from "../types";
import MediaControls from "./MediaControls";

function duration(seconds?: number | null) {
  if (seconds == null) return "—";
  const minutes = Math.floor(seconds / 60);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

export default function MediaSessionCard({ session }: { session: MediaSession }) {
  const active = session.state !== "stopped";
  const progress = session.position_seconds != null && session.duration_seconds ? Math.min(100, session.position_seconds / session.duration_seconds * 100) : 0;
  return (
    <article className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="grid grid-cols-[88px_minmax(0,1fr)] gap-4 p-4 max-sm:grid-cols-[64px_minmax(0,1fr)]">
        {session.item_id ? <img className="aspect-[2/3] w-full rounded-md bg-[var(--surface-muted)] object-cover" src={`/api/media/items/${session.item_id}/image?width=264`} alt={`${session.title ?? session.device_name} artwork`} /> : <span className="grid aspect-[2/3] w-full place-items-center rounded-md bg-[var(--surface-muted)]"><Monitor className="size-5 text-[var(--text-muted)]" /></span>}
        <div className="min-w-0 py-1"><div className="flex items-start justify-between gap-3"><div className="min-w-0"><h3 className="m-0 truncate text-sm font-semibold">{session.title ?? (active ? "Unknown title" : session.device_name)}</h3><p className="m-0 mt-1 truncate text-[10px] text-[var(--text-muted)]">{session.series_name ? `${session.series_name}${session.season_name ? ` · ${session.season_name}` : ""}` : session.client}</p></div><span className={`inline-flex items-center gap-1 text-[9px] font-medium ${session.state === "playing" ? "text-emerald-500" : session.state === "paused" ? "text-amber-500" : "text-[var(--text-muted)]"}`}>{session.state === "playing" ? <CirclePlay className="size-3.5" /> : session.state === "paused" ? <CirclePause className="size-3.5" /> : <Monitor className="size-3.5" />}<span className="capitalize">{session.state}</span></span></div><div className="mt-5 grid gap-2 text-[9px] text-[var(--text-muted)]"><span className="flex items-center gap-1.5"><Monitor className="size-3" />{session.device_name}</span>{session.user_name && <span className="flex items-center gap-1.5"><User className="size-3" />{session.user_name}</span>}</div>{active && <div className="mt-5"><div className="mb-1.5 flex justify-between text-[8px] text-[var(--text-muted)]"><span>{duration(session.position_seconds)}</span><span>{duration(session.duration_seconds)}</span></div><div className="h-1 overflow-hidden rounded-full bg-[var(--surface-muted)]"><i className="block h-full rounded-full bg-[var(--accent)]" style={{ width: `${progress}%` }} /></div></div>}<MediaControls session={session} /></div>
      </div>
    </article>
  );
}
