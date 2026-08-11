import { LoaderCircle, RadioTower } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { ThreadIntegrationSettings } from "../types";

export default function ThreadIntegrationForm({ settings, onCancel, onSaved }: { settings: ThreadIntegrationSettings; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "thread", enabled, scan_seconds: scanSeconds, search_seconds: searchSeconds }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><RadioTower className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Automatic Thread discovery</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Find every standards-compliant border router directly through local MeshCoP announcements.</small></span>
      <input aria-label="Automatic Thread discovery" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Scan interval<input aria-label="Thread scan interval" className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" max={3600} min={10} onChange={(event) => setScanSeconds(event.currentTarget.valueAsNumber)} type="number" value={scanSeconds} /></label>
      <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Search window<input aria-label="Thread search window" className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" max={30} min={1} onChange={(event) => setSearchSeconds(event.currentTarget.valueAsNumber)} type="number" value={searchSeconds} /></label>
    </div>
    <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Apple border routers publish their presence and Thread network identity, but Apple does not export the operational dataset. Haven uses Matter multi-admin for devices already joined to Apple Home.</p>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !Number.isFinite(scanSeconds) || !Number.isFinite(searchSeconds)} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Thread setup"}</button></div>
  </form>;
}
