import { CirclePause, CirclePlay, Film, Server } from "lucide-react";
import { useMediaQuery } from "../queries/useMediaQuery";

function formatDuration(seconds?: number | null) {
  if (seconds == null) return "—";
  const minutes = Math.floor(seconds / 60);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

export default function MediaActivityCard() {
  const media = useMediaQuery();
  if (media.isPending) return null;
  const sessions = (media.data?.sessions ?? []).filter((session) => session.state !== "stopped");
  if (media.isError || media.data?.status === "error") return <section className="mb-5 flex items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4"><Server className="size-4 text-[var(--text-muted)]" /><div><strong className="block text-xs">Jellyfin is reconnecting</strong><small className="text-[9px] text-[var(--text-muted)]">Haven will restore playback awareness automatically.</small></div></section>;
  if (!sessions.length) return null;
  return (
    <section className="mb-5 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <header className="flex items-center justify-between border-b border-[var(--separator)] px-4 py-3"><div className="flex items-center gap-2"><span className="grid size-8 place-items-center rounded-md bg-violet-500/10 text-violet-500"><Film className="size-4" /></span><div><h2 className="m-0 text-xs font-semibold">Now playing</h2><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">{media.data?.server_name ?? "Jellyfin"} · locally observed</p></div></div><span className="text-[9px] font-medium text-emerald-500">{sessions.length} active</span></header>
      <div className="divide-y divide-[var(--separator)]">{sessions.map((session) => { const progress = session.position_seconds != null && session.duration_seconds ? Math.min(100, session.position_seconds / session.duration_seconds * 100) : 0; return <div key={session.id} className="grid grid-cols-[44px_minmax(0,1fr)_auto] items-center gap-3 p-4">{session.item_id ? <img className="size-11 rounded-md bg-[var(--surface-muted)] object-cover" src={`/api/media/items/${session.item_id}/image?width=176`} alt="" /> : <span className="grid size-11 place-items-center rounded-md bg-[var(--surface-muted)]"><Film className="size-4 text-[var(--text-muted)]" /></span>}<div className="min-w-0"><strong className="block truncate text-xs">{session.title ?? "Unknown title"}</strong><small className="mt-0.5 block truncate text-[9px] text-[var(--text-muted)]">{session.series_name ? `${session.series_name} · ` : ""}{session.device_name}{session.user_name ? ` · ${session.user_name}` : ""}</small><div className="mt-2 h-0.5 overflow-hidden rounded-full bg-[var(--surface-muted)]"><i className="block h-full rounded-full bg-[var(--accent)]" style={{ width: `${progress}%` }} /></div></div><div className="text-right">{session.state === "paused" ? <CirclePause className="ml-auto size-4 text-amber-500" /> : <CirclePlay className="ml-auto size-4 text-emerald-500" />}<small className="mt-1 block text-[8px] text-[var(--text-muted)]">{formatDuration(session.position_seconds)} / {formatDuration(session.duration_seconds)}</small></div></div>; })}</div>
    </section>
  );
}
