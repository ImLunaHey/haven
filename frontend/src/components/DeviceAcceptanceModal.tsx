import { ArrowRight, Check, Sparkles, X } from "lucide-react";
import { useEffect, useState } from "react";
import type { Device, DeviceCertification, Room } from "../types";
import DeviceCertificationPanel from "./DeviceCertificationPanel";

export default function DeviceAcceptanceModal({
  device,
  room,
  onAutomate,
  onClose,
}: {
  device: Device;
  room: Room;
  onAutomate: () => void;
  onClose: () => void;
}) {
  const [result, setResult] = useState<DeviceCertification | null>(null);

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label="Close device acceptance" className="absolute inset-0 border-0 bg-black/50 backdrop-blur-[3px]" onClick={onClose} type="button" />
      <section aria-labelledby="device-acceptance-title" aria-modal="true" className="relative z-1 max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:rounded-b-none" role="dialog">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-[var(--success-soft)] text-[var(--success)]"><Check className="size-5" /></span>
          <div className="min-w-0 flex-1"><h2 id="device-acceptance-title" className="m-0 truncate text-base font-semibold">{device.name} joined {room.name}</h2><p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Prove the useful paths before relying on it</p></div>
          <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
        </header>
        <div className="grid gap-4 p-4">
          <ol className="grid grid-cols-3 gap-2 p-0 text-[9px] max-sm:grid-cols-1">
            <li className="flex items-center gap-2 rounded-lg bg-[var(--success-soft)] px-3 py-2 text-[var(--success)]"><Check className="size-3.5" />Connected</li>
            <li className={`flex items-center gap-2 rounded-lg px-3 py-2 ${result ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{result ? <Check className="size-3.5" /> : <span className="grid size-3.5 place-items-center rounded-full border">2</span>}Evidence</li>
            <li className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] px-3 py-2 text-[var(--text-muted)]"><span className="grid size-3.5 place-items-center rounded-full border">3</span>Automate</li>
          </ol>
          <DeviceCertificationPanel deviceId={device.id} onCompleted={setResult} />
          <div className="flex items-center justify-between gap-3 rounded-xl bg-[var(--surface-muted)] p-4"><div className="flex min-w-0 gap-3"><Sparkles className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><div><b className="block text-xs">Make it useful automatically</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Haven will offer safe routines based on this device’s room and capabilities.</p></div></div><button className="inline-flex min-h-10 shrink-0 items-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={onAutomate} type="button">Choose routines<ArrowRight className="size-3.5" /></button></div>
        </div>
      </section>
    </div>
  );
}
