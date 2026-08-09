import { CircleDot, ScanSearch } from "lucide-react";
import type { CameraDevice, CameraRecordingMode } from "../types";
import { useUpdateCameraRecording } from "../queries/useUpdateCameraRecording";
import { useProtectDiagnosticsQuery } from "../queries/useProtectDiagnosticsQuery";

const modes: { value: CameraRecordingMode; label: string }[] = [
  { value: "never", label: "Off" },
  { value: "detections", label: "Detections" },
  { value: "always", label: "Continuous" },
];

export default function CameraRecordingControls({ camera }: { camera: CameraDevice }) {
  const update = useUpdateCameraRecording(camera.id);
  const diagnostics = useProtectDiagnosticsQuery();
  const isProtect = camera.integration === "unifi_protect";
  const managementDenied = isProtect && diagnostics.data?.management_access === "denied";
  const save = (mode: CameraRecordingMode, motionDetection = camera.motion_detection) =>
    update.mutate({ mode, motion_detection: motionDetection });
  return (
    <section className="mt-3 rounded-lg border border-[var(--separator)] p-4">
      <div className="flex items-start gap-3"><CircleDot className="mt-0.5 size-3.5 text-[var(--accent)]" /><div><h3 className="m-0 text-xs font-semibold">Recording</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{isProtect ? "Stored locally by UniFi Protect. Detection mode keeps event clips without recording continuously." : "Virtual recording modes let you exercise camera automations without physical hardware."}</p></div></div>
      <div className="mt-3 grid grid-cols-3 gap-1 rounded-md bg-[var(--surface-muted)] p-1" role="group" aria-label="Recording mode">
        {modes.map((mode) => <button type="button" className={`min-w-0 rounded-sm px-2 py-2 text-[9px] font-medium ${camera.recording_mode === mode.value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)]"}`} aria-pressed={camera.recording_mode === mode.value} disabled={update.isPending || managementDenied} onClick={() => save(mode.value, mode.value !== "never")} key={mode.value}>{mode.label}</button>)}
      </div>
      <button type="button" className="mt-2 flex w-full items-center justify-between gap-3 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 py-2.5 text-left" disabled={update.isPending || managementDenied || camera.recording_mode === "never"} onClick={() => save(camera.recording_mode, !camera.motion_detection)} aria-label={`${camera.motion_detection ? "Disable" : "Enable"} motion detection`}><span className="flex items-center gap-2 text-[10px] font-medium"><ScanSearch className="size-3.5 text-[var(--text-muted)]" />Motion detection</span><span className={`rounded-full px-2 py-0.5 text-[8px] ${camera.motion_detection ? "bg-[color-mix(in_srgb,var(--success)_12%,transparent)] text-[var(--success)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}>{camera.motion_detection ? "Enabled" : "Disabled"}</span></button>
      {managementDenied && <p className="m-0 mt-2 text-[9px] leading-relaxed text-[var(--warning)]">Controls are disabled until the dedicated UniFi account receives Protect camera-management permission.</p>}
      {update.isError && <p className="m-0 mt-2 text-[9px] leading-relaxed text-[var(--danger)]" role="alert">{update.error.message.includes("403") ? "The UniFi account needs Protect camera-management permission." : "Protect could not apply that recording setting."}</p>}
    </section>
  );
}
