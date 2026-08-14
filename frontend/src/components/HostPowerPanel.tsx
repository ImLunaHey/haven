import { Activity, CheckCircle2, Gauge, ShieldAlert, ThermometerSun, Zap } from "lucide-react";
import type { Device } from "../types";

function booleanValue(device: Device, name: string) {
  return device.capabilities.find((capability) => capability.name.toLowerCase() === name)?.value === true;
}

export default function HostPowerPanel({ device }: { device: Device }) {
  const problem = booleanValue(device, "under-voltage detected");
  const underVoltageNow = booleanValue(device, "under-voltage now");
  const throttled = booleanValue(device, "cpu throttled");
  const frequencyCapped = booleanValue(device, "frequency capped");
  const thermalLimit = booleanValue(device, "thermal soft limit");
  const historical = [
    ["Under-voltage", booleanValue(device, "under-voltage detected")],
    ["CPU throttled", booleanValue(device, "cpu throttled before")],
    ["Frequency capped", booleanValue(device, "frequency capped before")],
    ["Thermal limit", booleanValue(device, "thermal soft limit before")],
  ] as const;
  const StatusIcon = problem ? ShieldAlert : CheckCircle2;

  return <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label="Raspberry Pi power health">
    <div className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className={`grid size-10 shrink-0 place-items-center rounded-lg ${problem ? "bg-red-500/10 text-red-500" : "bg-emerald-500/10 text-emerald-500"}`}><Zap className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">{problem ? "Power issue detected" : "Power supply healthy"}</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Raspberry Pi firmware and voltage diagnostics</p></div><span className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[9px] font-semibold ${problem ? "bg-red-500/10 text-red-600 [[data-theme=dark]_&]:text-red-400" : "bg-emerald-500/10 text-emerald-600 [[data-theme=dark]_&]:text-emerald-400"}`}><StatusIcon className="size-3" />{problem ? "Attention" : "Nominal"}</span></div>
    <dl className="grid grid-cols-4 gap-px bg-[var(--separator)] max-sm:grid-cols-2"><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Zap className="size-3" />Voltage</dt><dd className="mt-1 text-sm font-semibold">{underVoltageNow ? "Low" : "Stable"}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Activity className="size-3" />CPU</dt><dd className="mt-1 text-sm font-semibold">{throttled ? "Throttled" : "Full speed"}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Gauge className="size-3" />Frequency</dt><dd className="mt-1 text-sm font-semibold">{frequencyCapped ? "Capped" : "Normal"}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><ThermometerSun className="size-3" />Thermal</dt><dd className="mt-1 text-sm font-semibold">{thermalLimit ? "Limited" : "Normal"}</dd></div></dl>
    <div className="border-t border-[var(--separator)] p-4"><p className="m-0 mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Since boot</p><div className="flex flex-wrap gap-2">{historical.map(([label, active]) => <span key={label} className={`rounded-full px-2.5 py-1 text-[9px] font-medium ${active ? "bg-amber-500/10 text-amber-600 [[data-theme=dark]_&]:text-amber-400" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{label} · {active ? "seen" : "clear"}</span>)}</div></div>
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Current and historical power faults are live automation triggers, so Haven can notify you before an unstable supply corrupts storage.</p>
  </section>;
}
