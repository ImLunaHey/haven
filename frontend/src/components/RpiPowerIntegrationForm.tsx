import { Activity, Cpu, LoaderCircle, ShieldCheck, Zap } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

export default function RpiPowerIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["rpi_power"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const valid = pollSeconds >= 5 && pollSeconds <= 3_600;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "rpi_power", enabled, poll_seconds: pollSeconds }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cpu className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Monitor this Raspberry Pi</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Read the host firmware or Linux voltage alarm directly. Haven stays disabled on unsupported hardware without inventing a device.</small></span><input aria-label="Monitor this Raspberry Pi" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>
    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Zap className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Under-voltage</b><small className="text-[8px] text-[var(--text-muted)]">Current and sticky alarm</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Activity className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Throttling</b><small className="text-[8px] text-[var(--text-muted)]">Frequency and CPU flags</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><ShieldCheck className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Fully local</b><small className="text-[8px] text-[var(--text-muted)]">No network or cloud calls</small></span></div></div>
    <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Check interval in seconds<input aria-label="Power check interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3_600} min={5} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label>
    <p className="m-0 rounded-lg bg-[var(--surface-muted)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]">On newer kernels Haven reads <code>rpi_volt</code>. Older Raspberry Pi firmware uses <code>get_throttled</code>. Every fault can trigger an automation or notification.</p>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save power monitoring"}</button></div>
  </form>;
}
