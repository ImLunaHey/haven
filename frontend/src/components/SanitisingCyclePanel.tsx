import { CheckCircle2, CircleStop, Clock3, ShieldCheck, Sparkles } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device } from "../types";
import {
  formatSanitisingDuration,
  sanitisingCapability,
  sanitisingDurationOptions,
  sanitisingNumber,
} from "./sanitisingCyclePanelModel";

export default function SanitisingCyclePanel({
  device,
  onCommand,
}: {
  device: Device;
  onCommand?: (capability: Capability, value: Capability["value"]) => void;
}) {
  const command = useDeviceCommand();
  const cycle = sanitisingCapability(device, "sanitising_cycle");
  const duration = sanitisingCapability(device, "sanitising_duration");
  const indicator = sanitisingCapability(device, "sanitising_indicator");
  const remaining = sanitisingNumber(device, "duration");
  const lastResult = device.capabilities.find((capability) => capability.name === "Last sanitising result");
  const active = cycle?.value === true;
  const disabled = command.isPending || !device.available;

  const send = (capability: Capability | undefined, value: Capability["value"]) => {
    if (!capability) return;
    if (onCommand) onCommand(capability, value);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value });
  };

  if (!cycle) return null;

  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Sanitising cycle">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${active ? "bg-violet-500/12 text-violet-500" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}>
          <Sparkles className={`size-5 ${active ? "animate-pulse" : ""}`} />
        </span>
        <div className="min-w-0 flex-1">
          <h3 className="m-0 text-xs font-semibold">{active ? "Sanitising now" : "Sanitising ready"}</h3>
          <p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Built-in high-energy visible-light cycle · local control</p>
        </div>
        <button type="button" disabled={disabled} onClick={() => send(cycle, !active)} className={`inline-flex min-h-9 items-center gap-2 rounded-lg px-3 text-[10px] font-semibold text-white transition disabled:opacity-45 ${active ? "bg-red-500 hover:bg-red-600" : "bg-violet-500 hover:bg-violet-600"}`}>
          {active ? <CircleStop className="size-3.5" /> : <Sparkles className="size-3.5" />}{active ? "Stop cycle" : "Start cycle"}
        </button>
      </header>

      <div className="grid grid-cols-3 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
        <div className="bg-[var(--surface)] p-4">
          <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Clock3 className="size-3" />Remaining</span>
          <strong className="mt-1 block text-sm">{active ? formatSanitisingDuration(remaining) : "Not running"}</strong>
        </div>
        <div className="bg-[var(--surface)] p-4">
          <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><CheckCircle2 className="size-3" />Last cycle</span>
          <strong className="mt-1 block truncate text-sm capitalize">{typeof lastResult?.value === "string" ? lastResult.value : "No result"}</strong>
        </div>
        <div className="bg-[var(--surface)] p-4">
          <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><ShieldCheck className="size-3" />Completion light</span>
          <button type="button" role="switch" aria-checked={indicator?.value === true} disabled={disabled || !indicator} onClick={() => send(indicator, indicator?.value !== true)} className={`mt-1 inline-flex min-h-7 items-center rounded-full px-2.5 text-[9px] font-semibold transition disabled:opacity-45 ${indicator?.value === true ? "bg-emerald-500/12 text-emerald-600 [[data-theme=dark]_&]:text-emerald-400" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{indicator?.value === true ? "Enabled" : "Disabled"}</button>
        </div>
      </div>

      {duration && <div className="border-t border-[var(--separator)] p-4"><div className="mb-3"><h4 className="m-0 text-[10px] font-semibold">Default cycle length</h4><p className="m-0 mt-0.5 text-[8px] text-[var(--text-muted)]">Used by manual starts and unattended automations</p></div><div className="grid grid-cols-3 gap-2">{sanitisingDurationOptions.map((seconds) => <button key={seconds} type="button" disabled={disabled || active} aria-pressed={duration.value === seconds} onClick={() => send(duration, seconds)} className={`min-h-9 rounded-lg border text-[10px] font-semibold transition disabled:opacity-45 ${duration.value === seconds ? "border-violet-500 bg-violet-500/10 text-violet-600 [[data-theme=dark]_&]:text-violet-400" : "border-[var(--separator)] bg-[var(--surface-muted)] hover:bg-[var(--surface)]"}`}>{formatSanitisingDuration(seconds)}</button>)}</div></div>}
      <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Cycle state, interruption results, and completion flow through Haven’s normal history, realtime, scene, and automation pipeline.</p>
    </section>
  );
}
