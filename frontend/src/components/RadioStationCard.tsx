import { Globe2, Play, Radio } from "lucide-react";
import { useState } from "react";
import type { RadioStation } from "../types";

export default function RadioStationCard({
  station,
  canPlay,
  starting,
  onPlay,
}: {
  station: RadioStation;
  canPlay: boolean;
  starting: boolean;
  onPlay: () => void;
}) {
  const [artworkFailed, setArtworkFailed] = useState(false);
  const technical = [station.codec, station.bitrate_kbps ? `${station.bitrate_kbps} kbps` : null]
    .filter(Boolean)
    .join(" · ");

  return (
    <article className="group flex min-w-0 flex-col overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="relative grid aspect-[16/10] place-items-center overflow-hidden bg-[var(--surface-muted)] text-[var(--text-muted)]">
        {station.artwork_url && !artworkFailed ? (
          <img
            alt={`${station.name} artwork`}
            className="size-full object-contain p-5 transition-transform group-hover:scale-[1.03]"
            decoding="async"
            loading="lazy"
            onError={() => setArtworkFailed(true)}
            src={station.artwork_url}
          />
        ) : (
          <div className="grid place-items-center gap-2 text-center"><Radio className="size-8 opacity-50" /><span className="max-w-32 text-[9px] font-medium">{station.name}</span></div>
        )}
        <span className="absolute bottom-2 right-2 rounded-full bg-black/65 px-2 py-1 text-[8px] font-semibold text-white backdrop-blur">{technical}</span>
      </div>
      <div className="flex flex-1 flex-col p-3">
        <h3 className="m-0 line-clamp-2 text-xs font-semibold leading-4">{station.name}</h3>
        <p className="mb-0 mt-1 flex items-center gap-1 truncate text-[9px] text-[var(--text-muted)]"><Globe2 className="size-3 shrink-0" />{[station.country, station.language].filter(Boolean).join(" · ") || "Internet radio"}</p>
        {station.tags.length > 0 && <div className="mt-2 flex min-w-0 gap-1 overflow-hidden">{station.tags.slice(0, 3).map((tag) => <span className="shrink-0 rounded-full bg-[var(--surface-muted)] px-2 py-0.5 text-[8px] text-[var(--text-muted)]" key={tag}>{tag}</span>)}</div>}
        <button
          aria-label={`Play ${station.name}`}
          className="mt-3 inline-flex min-h-9 w-full items-center justify-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-40"
          disabled={!canPlay || starting}
          onClick={onPlay}
          type="button"
        >
          <Play className="size-3" />{starting ? "Starting…" : canPlay ? "Play on renderer" : "Choose a renderer"}
        </button>
      </div>
    </article>
  );
}
