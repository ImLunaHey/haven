import { Bluetooth, LoaderCircle, ScanSearch } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

export default function BluetoothIntegrationForm({
  settings,
  onCancel,
  onSaved,
}: {
  settings: IntegrationSettings["bluetooth"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [adapter, setAdapter] = useState(settings.adapter);
  const [activeScan, setActiveScan] = useState(settings.active_scan);
  const fieldClass = "min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none transition focus:border-[var(--accent)]";

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate(
      { integration: "bluetooth", enabled, adapter: adapter.trim(), active_scan: activeScan },
      { onSuccess: onSaved },
    );
  };

  return (
    <form className="grid gap-5 p-5" onSubmit={submit}>
      <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Bluetooth className="size-4.5" /></span>
        <span className="min-w-0 flex-1"><b className="block text-xs">Bluetooth</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover BTHome sensors, iBeacon trackers, and local GATT devices directly from the Haven host.</small></span>
        <input aria-label="Enable Bluetooth" className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
        <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
      </label>

      <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">
        Host adapter
        <input className={fieldClass} required={enabled} value={adapter} onChange={(event) => setAdapter(event.target.value)} placeholder="auto" spellCheck={false} />
        <small className="font-normal leading-relaxed">Use <code>auto</code> unless the host has more than one Bluetooth controller.</small>
      </label>

      <label className="flex cursor-pointer items-center gap-3 rounded-xl border border-[var(--separator)] p-4">
        <ScanSearch className="size-4 shrink-0 text-[var(--text-muted)]" />
        <span className="min-w-0 flex-1"><b className="block text-[11px]">Active device discovery</b><small className="mt-0.5 block text-[9px] leading-relaxed text-[var(--text-muted)]">Also look for connectable Bluetooth devices. Passive BTHome and iBeacon broadcasts work without this.</small></span>
        <input aria-label="Use active device discovery" className="peer sr-only" type="checkbox" checked={activeScan} onChange={(event) => setActiveScan(event.target.checked)} />
        <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
      </label>

      <p className="m-0 text-[10px] text-[var(--text-muted)]">{settings.encrypted_device_count} encrypted BTHome keys · {settings.gatt_device_count} configured GATT devices</p>
      {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4">
        <button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button>
        <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && !adapter.trim())} type="submit">
          {update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Bluetooth setup"}
        </button>
      </div>
    </form>
  );
}
