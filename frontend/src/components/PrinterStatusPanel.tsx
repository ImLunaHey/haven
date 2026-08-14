import { CheckCircle2, Clock3, FileStack, Printer, TriangleAlert } from "lucide-react";
import type { Capability, Device } from "../types";

function byName(device: Device, name: string) {
  return device.capabilities.find((capability) => capability.name.toLowerCase() === name);
}

function supplyCapabilities(device: Device) {
  return device.capabilities.filter((capability) => capability.name.toLowerCase().endsWith(" level") && capability.unit === "%" && typeof capability.value === "number");
}

function textValue(capability: Capability | undefined, fallback: string) {
  return typeof capability?.value === "string" ? capability.value.replaceAll("_", " ") : fallback;
}

export default function PrinterStatusPanel({ device }: { device: Device }) {
  const state = textValue(byName(device, "printer state"), device.available ? "ready" : "unavailable");
  const jobs = byName(device, "queued jobs")?.value;
  const accepting = byName(device, "accepting jobs")?.value;
  const attention = byName(device, "needs attention")?.value === true;
  const notices = textValue(byName(device, "printer notices"), attention ? "Check the printer" : "No active notices");
  const uptime = byName(device, "printer uptime")?.value;
  const supplies = supplyCapabilities(device);
  const StatusIcon = attention ? TriangleAlert : CheckCircle2;

  return <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label="Printer status">
    <div className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className={`grid size-10 shrink-0 place-items-center rounded-lg ${attention ? "bg-amber-500/10 text-amber-500" : "bg-emerald-500/10 text-emerald-500"}`}><Printer className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold capitalize">{state}</h3><p className="m-0 mt-1 truncate text-[9px] text-[var(--text-muted)]">{notices}</p></div><span className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[9px] font-semibold ${attention ? "bg-amber-500/10 text-amber-600 [[data-theme=dark]_&]:text-amber-400" : "bg-emerald-500/10 text-emerald-600 [[data-theme=dark]_&]:text-emerald-400"}`}><StatusIcon className="size-3" />{attention ? "Needs attention" : "Ready"}</span></div>
    <dl className="grid grid-cols-3 gap-px bg-[var(--separator)] max-sm:grid-cols-1"><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><FileStack className="size-3" />Queue</dt><dd className="mt-1 text-sm font-semibold">{typeof jobs === "number" ? `${jobs} ${jobs === 1 ? "job" : "jobs"}` : "Unknown"}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><CheckCircle2 className="size-3" />New jobs</dt><dd className="mt-1 text-sm font-semibold">{typeof accepting === "boolean" ? accepting ? "Accepted" : "Paused" : "Unknown"}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Clock3 className="size-3" />Uptime</dt><dd className="mt-1 text-sm font-semibold">{typeof uptime === "number" ? `${Math.floor(uptime / 3600)}h` : "Unknown"}</dd></div></dl>
    {supplies.length > 0 && <div className="grid gap-3 border-t border-[var(--separator)] p-4 sm:grid-cols-2">{supplies.map((supply) => { const value = supply.value as number; return <div key={supply.id}><div className="mb-1.5 flex items-center justify-between gap-3 text-[9px]"><span className="truncate capitalize">{supply.name.replace(/ level$/i, "")}</span><strong>{Math.round(value)}%</strong></div><div className="h-1.5 overflow-hidden rounded-full bg-[var(--surface-muted)]"><i className={`block h-full rounded-full ${value < 15 ? "bg-amber-500" : "bg-[var(--accent)]"}`} style={{ width: `${Math.max(0, Math.min(100, value))}%` }} /></div></div>; })}</div>}
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Queue, supply, and attention changes are available as automation triggers—no manual refresh needed.</p>
  </section>;
}
