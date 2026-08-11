import { Gauge, Wind, X } from "lucide-react";
import { useEffect } from "react";
import { displayValue } from "../domain";
import type { Capability } from "../types";
import { AIR_QUALITY_LEVELS, airQualityLevel } from "./airQualityLevels";

type Props = {
  quality: Capability;
  carbonDioxide?: Capability;
  pm25?: Capability;
  roomName: string;
  onClose: () => void;
};

export default function AirQualityDetailModal({ quality, carbonDioxide, pm25, roomName, onClose }: Props) {
  const current = airQualityLevel(String(quality.value));
  const position = AIR_QUALITY_LEVELS.findIndex((level) => level.id === current.id);

  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-60 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label="Close air quality details" className="absolute inset-0 border-0 bg-black/55 backdrop-blur-[3px]" onClick={onClose} type="button" />
      <section aria-labelledby="air-quality-title" aria-modal="true" className="relative z-1 max-h-[92vh] w-full max-w-xl overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:max-h-[94vh] max-sm:rounded-b-none" role="dialog">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
          <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${current.tone}`}><Gauge className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 className="m-0 text-sm font-semibold" id="air-quality-title">Air quality</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{roomName} · live sensor assessment</p>
          </div>
          <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
        </header>

        <div className="grid gap-5 p-5 max-sm:p-4">
          <section className={`rounded-xl p-5 ${current.tone}`}>
            <p className="m-0 text-[9px] font-semibold uppercase tracking-widest opacity-80">Current assessment</p>
            <div className="mt-2 flex items-end justify-between gap-4">
              <strong className="text-3xl font-semibold">{current.label}</strong>
              {position >= 0 && <span className="text-[10px] font-semibold">Level {position + 1} of {AIR_QUALITY_LEVELS.length}</span>}
            </div>
            <p className="m-0 mt-2 text-xs leading-relaxed opacity-85">{current.detail}</p>
          </section>

          <div aria-label={`Air quality scale, current level ${current.label}`} className="grid grid-cols-6 gap-1">
            {AIR_QUALITY_LEVELS.map((level) => (
              <span className={`h-2 rounded-full ${level.dot} ${level.id === current.id ? "ring-2 ring-[var(--text)] ring-offset-2 ring-offset-[var(--surface)]" : "opacity-35"}`} key={level.id} title={level.label} />
            ))}
          </div>

          <section>
            <h3 className="m-0 text-xs font-semibold">What the levels mean</h3>
            <div className="mt-3 grid gap-1.5">
              {AIR_QUALITY_LEVELS.map((level, index) => {
                const selected = level.id === current.id;
                return (
                  <div aria-current={selected ? "true" : undefined} className={`flex items-center gap-3 rounded-lg border px-3 py-2.5 ${selected ? "border-[var(--text)] bg-[var(--surface-muted)]" : "border-transparent"}`} key={level.id}>
                    <span className={`size-2.5 shrink-0 rounded-full ${level.dot}`} />
                    <span className="w-5 shrink-0 text-[9px] font-semibold text-[var(--text-muted)]">{index + 1}</span>
                    <span className="min-w-0 flex-1"><b className="block text-[10px]">{level.label}</b><small className="block text-[9px] leading-relaxed text-[var(--text-muted)]">{level.detail}</small></span>
                    {selected && <span className="shrink-0 text-[8px] font-semibold uppercase tracking-wide">You are here</span>}
                  </div>
                );
              })}
            </div>
          </section>

          <section className="grid grid-cols-2 gap-3" aria-label="Current pollutant readings">
            <div className="rounded-xl bg-[var(--surface-muted)] p-4"><span className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><Wind className="size-3.5" />Carbon dioxide</span><strong className="mt-2 block text-xl">{displayValue(carbonDioxide)}</strong></div>
            <div className="rounded-xl bg-[var(--surface-muted)] p-4"><span className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><Gauge className="size-3.5" />PM2.5</span><strong className="mt-2 block text-xl">{displayValue(pm25)}</strong></div>
          </section>

          <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">The overall level is reported by the sensor’s own combined assessment. CO₂ and PM2.5 are shown separately so you can see which reading may need attention.</p>
        </div>
      </section>
    </div>
  );
}
