import { ArrowUpRight, Camera, CircleDot } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router-dom";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import CameraLivePreview from "./CameraLivePreview";

export default function HomeCameraCard() {
  const { t } = useTranslation();
  const cameras = useCamerasQuery();

  if (cameras.isPending || cameras.isError || cameras.data.length === 0) return null;

  const camera = cameras.data.find((candidate) => candidate.online) ?? cameras.data[0];
  const online = cameras.data.filter((candidate) => candidate.online).length;

  return (
    <Link
      aria-label={t("home.openCamera", { name: camera.name })}
      className="group relative block overflow-hidden rounded-xl border border-[var(--separator)] bg-black text-white shadow-sm"
      to="/cameras"
    >
      <div className="h-44 sm:h-48">
        <CameraLivePreview
          cameraId={camera.id}
          cameraName={camera.name}
          height={360}
          intervalMs={5_000}
          online={camera.online}
          streamUrl={camera.live_stream_url}
          width={640}
        />
      </div>
      <div className="pointer-events-none absolute inset-x-0 bottom-0 flex items-end justify-between gap-3 bg-linear-to-t from-black/85 via-black/45 to-transparent px-4 pb-4 pt-12">
        <div className="min-w-0">
          <span className="mb-1 flex items-center gap-1.5 text-[8px] font-semibold uppercase tracking-[.12em] text-white/70">
            <Camera className="size-3" />{t("home.liveCamera")}
          </span>
          <h2 className="m-0 truncate text-sm font-semibold capitalize">{camera.name}</h2>
          <p className="m-0 mt-0.5 flex items-center gap-1.5 text-[9px] text-white/70">
            <CircleDot className="size-3" />{t("home.camerasOnline", { online, total: cameras.data.length })}
          </p>
        </div>
        <ArrowUpRight className="size-4 shrink-0 transition-transform group-hover:-translate-y-0.5 group-hover:translate-x-0.5" />
      </div>
    </Link>
  );
}
