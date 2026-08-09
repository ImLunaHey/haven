import { Film, Play, Star } from "lucide-react";
import { useState } from "react";
import { useMediaCommand } from "../queries/useMediaCommand";
import type { MediaItem, MediaSession } from "../types";

function runningTime(seconds?: number | null) {
  if (seconds == null) return null;
  const minutes = Math.round(seconds / 60);
  return minutes >= 60 ? `${Math.floor(minutes / 60)}h ${minutes % 60}m` : `${minutes}m`;
}

export default function MediaItemCard({ item, sessions }: { item: MediaItem; sessions: MediaSession[] }) {
  const controllable = sessions.filter((session) => session.supports_remote_control);
  const [sessionId, setSessionId] = useState(controllable[0]?.id ?? "");
  const command = useMediaCommand();
  return (
    <article className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="relative aspect-[2/3] bg-[var(--surface-muted)]">
        {item.has_image ? <img className="size-full object-cover" src={`/api/media/items/${item.id}/image?width=480`} alt={`${item.name} artwork`} loading="lazy" /> : <span className="grid size-full place-items-center"><Film className="size-8 text-[var(--text-muted)]" /></span>}
        <span className="absolute left-2 top-2 rounded-full bg-black/70 px-2 py-1 text-[8px] font-semibold uppercase tracking-wider text-white">{item.media_type}</span>
      </div>
      <div className="p-3">
        <h3 className="m-0 truncate text-xs font-semibold">{item.name}</h3>
        <p className="m-0 mt-1 truncate text-[9px] text-[var(--text-muted)]">{[item.series_name, item.production_year, runningTime(item.duration_seconds)].filter(Boolean).join(" · ") || "Local library"}</p>
        {item.community_rating != null && <span className="mt-2 flex items-center gap-1 text-[9px] text-[var(--text-muted)]"><Star className="size-3 fill-amber-400 text-amber-400" />{item.community_rating.toFixed(1)}</span>}
        <div className="mt-3 flex gap-2">
          <select className="min-w-0 flex-1" value={sessionId} onChange={(event) => setSessionId(event.target.value)} aria-label={`Player for ${item.name}`} disabled={!controllable.length}>{controllable.length ? controllable.map((session) => <option value={session.id} key={session.id}>{session.device_name}</option>) : <option value="">No controllable player</option>}</select>
          <button type="button" className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent)] text-white disabled:opacity-40" onClick={() => command.mutate({ sessionId, command: { type: "play_item", item_id: item.id } })} disabled={!sessionId || command.isPending} aria-label={`Play ${item.name}`}><Play className="size-4 fill-current" /></button>
        </div>
        {command.isError && <p className="m-0 mt-2 text-[9px] text-red-500">Could not start playback.</p>}
      </div>
    </article>
  );
}
