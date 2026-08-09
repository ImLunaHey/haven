import { Film } from "lucide-react";
import { useState } from "react";

type MediaArtworkProps = {
  src?: string | null;
  title: string;
  className?: string;
};

export default function MediaArtwork({ src, title, className = "" }: MediaArtworkProps) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const failed = Boolean(src && failedSrc === src);

  if (!src || failed) {
    return (
      <span
        className={`grid size-full place-items-center bg-[var(--surface-muted)] px-3 text-center ${className}`}
        role="img"
        aria-label={`${title} artwork unavailable`}
      >
        <span className="flex flex-col items-center justify-center gap-2 text-[var(--text-muted)]">
          <Film className="size-7" aria-hidden="true" />
          <span className="text-[9px] font-medium leading-tight">Artwork unavailable</span>
        </span>
      </span>
    );
  }

  return (
    <img
      className={`size-full bg-[var(--surface-muted)] object-cover ${className}`}
      src={src}
      alt={`${title} artwork`}
      loading="lazy"
      onError={() => setFailedSrc(src)}
    />
  );
}
