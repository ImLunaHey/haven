import { Camera, LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";

export default function CameraLivePreview({
  cameraId,
  cameraName,
  online,
  intervalMs = 1_500,
  width = 1280,
  height = 720,
  streamUrl,
}: {
  cameraId: string;
  cameraName: string;
  online: boolean;
  intervalMs?: number;
  width?: number;
  height?: number;
  streamUrl?: string | null;
}) {
  const [frame, setFrame] = useState(() => Date.now());
  const [loaded, setLoaded] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!online) return;
    if (streamUrl) return;
    const timer = window.setInterval(() => setFrame(Date.now()), intervalMs);
    return () => window.clearInterval(timer);
  }, [intervalMs, online, streamUrl]);

  if (!online) {
    return <div className="grid h-full place-items-center bg-black text-zinc-500"><span className="grid justify-items-center gap-2 text-[10px]"><Camera className="size-6" />Camera unavailable</span></div>;
  }

  return (
    <div className="relative h-full overflow-hidden bg-black">
      {!loaded && !failed && <LoaderCircle className="absolute left-1/2 top-1/2 z-1 size-5 -translate-x-1/2 -translate-y-1/2 animate-spin text-white/60" aria-label="Loading camera preview" />}
      {failed && <div className="absolute inset-0 grid place-items-center text-zinc-500"><span className="grid justify-items-center gap-2 text-[10px]"><Camera className="size-6" />Preview reconnecting…</span></div>}
      <img
        src={streamUrl ?? `/api/cameras/${encodeURIComponent(cameraId)}/snapshot?width=${width}&height=${height}&frame=${frame}`}
        alt={`${cameraName} live preview`}
        className={`h-full w-full object-cover transition-opacity duration-300 ${loaded ? "opacity-100" : "opacity-0"}`}
        onLoad={() => { setLoaded(true); setFailed(false); }}
        onError={() => { setLoaded(false); setFailed(true); }}
      />
      {loaded && <span className="absolute left-3 top-3 inline-flex items-center gap-1.5 rounded-full bg-black/55 px-2 py-1 text-[8px] font-semibold uppercase tracking-wider text-white backdrop-blur"><i className="size-1.5 rounded-full bg-emerald-400" />Live</span>}
    </div>
  );
}
