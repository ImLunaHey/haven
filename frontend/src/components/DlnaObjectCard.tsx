import { Film, Folder, Image, Music2, Play, Radio } from "lucide-react";
import { useState } from "react";
import type { DlnaObject } from "../types";

export default function DlnaObjectCard({ item, canPlay, playing, onOpen, onPlay }: { item: DlnaObject; canPlay: boolean; playing: boolean; onOpen: () => void; onPlay: () => void }) {
  const [artworkFailed, setArtworkFailed] = useState(false);
  const Icon = item.kind === "container" ? Folder : item.kind === "audio" ? Music2 : item.kind === "video" ? Film : item.kind === "image" ? Image : Radio;
  const formats = [...new Set(item.resources.flatMap((resource) => resource.mime_type ? [resource.mime_type] : []))];
  const formatSummary = formats.length > 1 ? `${formats.length} compatible formats` : formats[0];
  const subtitle = item.kind === "container" ? `${item.child_count ?? 0} items` : [item.artist, item.album, formatSummary].filter(Boolean).join(" · ") || item.kind;
  return <article className="group overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
    <button aria-label={item.kind === "container" ? `Open ${item.title}` : `Inspect ${item.title}`} className="relative grid aspect-video w-full place-items-center overflow-hidden border-0 bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={item.kind === "container" ? onOpen : undefined} type="button">
      {item.album_art_url && !artworkFailed ? <img alt="" className="size-full object-cover transition group-hover:scale-[1.02]" onError={() => setArtworkFailed(true)} src={item.album_art_url} /> : <Icon className="size-8 opacity-60" />}
      {item.kind === "container" && <span className="absolute bottom-2 right-2 rounded-full bg-black/60 px-2 py-1 text-[8px] font-medium text-white backdrop-blur">Open</span>}
    </button>
    <div className="p-3"><h3 className="m-0 truncate text-xs font-semibold">{item.title}</h3><p className="m-0 mt-1 truncate text-[9px] text-[var(--text-muted)]">{subtitle}</p>{item.kind !== "container" && <button className="mt-3 inline-flex min-h-8 w-full items-center justify-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-40" disabled={!canPlay || playing || !item.resources.length} onClick={onPlay} type="button"><Play className="size-3" />{playing ? "Negotiating…" : canPlay ? "Play on renderer" : "Choose a renderer"}</button>}</div>
  </article>;
}
