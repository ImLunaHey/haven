import { Brain, CircleDot, Clock, Cpu, Mic, Network, Radio, Video, X, Zap } from "lucide-react";
import { useEffect } from "react";
import type { CameraDevice } from "../types";
import CameraLivePreview from "./CameraLivePreview";
import CameraRecordingControls from "./CameraRecordingControls";
import ProtectDiagnosticsPanel from "./ProtectDiagnosticsPanel";
import OnvifCameraPanel from "./OnvifCameraPanel";

export default function CameraDetailModal({ camera, onClose }: { camera: CameraDevice; onClose: () => void }) {
  const primaryChannel = camera.channels[0];
  const isGeneric = camera.integration === "generic_camera";
  const isProtect = camera.integration === "unifi_protect";
  const isOnvif = camera.integration === "onvif";
  const snapshotIntervalMs = primaryChannel && primaryChannel.fps > 0 ? Math.max(1_000, Math.round(1_000 / primaryChannel.fps)) : 1_500;
  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => { document.body.style.overflow = previousOverflow; window.removeEventListener("keydown", closeOnEscape); };
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-[720px]:items-end max-[720px]:p-0" role="presentation">
      <button type="button" className="absolute inset-0 border-0 bg-black/55 backdrop-blur-[2px]" aria-label="Close camera details" onClick={onClose} />
      <section className="relative z-1 max-h-[92vh] w-full max-w-4xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:max-h-[94vh] max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="camera-detail-title">
        <header className="sticky top-0 z-3 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg"><span className="grid size-10 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Video className="size-5" /></span><div className="min-w-0 flex-1"><h2 id="camera-detail-title" className="m-0 truncate text-base font-semibold capitalize">{camera.name}</h2><p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{camera.model} · {camera.online ? "Live locally" : "Unavailable"}</p></div><button type="button" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button></header>
        <div className="p-4">
          <div className="aspect-video overflow-hidden rounded-lg border border-black/40 bg-black"><CameraLivePreview cameraId={camera.id} cameraName={camera.name} online={camera.online} streamUrl={camera.live_stream_url} intervalMs={snapshotIntervalMs} /></div>
          <div className="mt-3 grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] max-sm:grid-cols-2">
            {[[Radio, "Status", camera.online ? "Online" : "Unavailable"], [CircleDot, isGeneric ? "View" : "Recording", isGeneric ? primaryChannel?.name ?? "Snapshot" : camera.recording ? "Active" : "Standby"], [Brain, "Detection", isGeneric ? "Not configured" : camera.has_smart_detect ? "Smart detection" : "Motion"], [Zap, "PoE draw", camera.poe_power_w != null ? `${camera.poe_power_w.toFixed(1)} W` : "Not reported"]].map(([Icon, label, value]) => { const SummaryIcon = Icon as typeof Radio; return <div key={String(label)} className="min-w-0 border-r border-[var(--separator)] p-3 last:border-r-0 max-sm:border-b max-sm:[&:nth-child(2)]:border-r-0 max-sm:[&:nth-last-child(-n+2)]:border-b-0"><SummaryIcon className="mb-2 size-3.5 text-[var(--text-muted)]" /><strong className="block truncate text-xs">{String(value)}</strong><small className="text-[9px] text-[var(--text-muted)]">{String(label)}</small></div>; })}
          </div>
          {!isGeneric && !isOnvif && <CameraRecordingControls camera={camera} />}
          {isProtect && <ProtectDiagnosticsPanel />}
          {isOnvif && <OnvifCameraPanel cameraId={camera.id} />}
          <div className="mt-5 grid grid-cols-2 gap-3 max-sm:grid-cols-1">
            <section className="rounded-lg border border-[var(--separator)] p-4"><h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><Network className="size-3.5 text-[var(--accent)]" />Network identity</h3><dl className="mt-4 grid gap-3 text-[10px]"><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">IP address</dt><dd className="font-medium">{camera.ip_address ?? "Not reported"}</dd></div><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">Connected through</dt><dd className="text-right font-medium">{camera.connected_to ?? (isProtect ? "UniFi Protect" : "Haven")}</dd></div><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">Network client</dt><dd className="break-all text-right font-mono text-[9px]">{camera.network_client_id ?? "Not reconciled"}</dd></div></dl></section>
            <section className="rounded-lg border border-[var(--separator)] p-4"><h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><Cpu className="size-3.5 text-[var(--accent)]" />Camera capabilities</h3><dl className="mt-4 grid gap-3 text-[10px]"><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">Primary stream</dt><dd className="font-medium">{primaryChannel ? `${primaryChannel.width}×${primaryChannel.height} · ${primaryChannel.fps}fps` : "Not reported"}</dd></div><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">Microphone</dt><dd className="flex items-center gap-1 font-medium"><Mic className="size-3" />{camera.microphone_enabled ? "Enabled" : "Disabled"}</dd></div><div className="flex justify-between gap-4"><dt className="text-[var(--text-muted)]">Package camera</dt><dd className="font-medium">{camera.has_package_camera ? "Available" : "Not fitted"}</dd></div></dl></section>
          </div>
          <details className="mt-3 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer list-none text-xs font-semibold">Advanced details</summary><dl className="mt-4 grid grid-cols-2 gap-3 text-[10px] max-sm:grid-cols-1"><div><dt className="text-[var(--text-muted)]">Firmware</dt><dd className="mt-1 font-medium">{camera.firmware ?? "Unknown"}</dd></div><div><dt className="text-[var(--text-muted)]">Last seen</dt><dd className="mt-1 flex items-center gap-1 font-medium"><Clock className="size-3" />{camera.last_seen ? new Date(camera.last_seen).toLocaleString([], { dateStyle: "medium", timeStyle: "short" }) : "Not reported"}</dd></div><div className="col-span-2 max-sm:col-span-1"><dt className="text-[var(--text-muted)]">{isProtect ? "Protect camera ID" : "Camera ID"}</dt><dd className="mt-1 break-all font-mono">{camera.id}</dd></div></dl></details>
        </div>
      </section>
    </div>
  );
}
