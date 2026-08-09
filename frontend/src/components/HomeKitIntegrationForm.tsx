import { Home, LoaderCircle } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

export default function HomeKitIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["homekit"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [storage, setStorage] = useState(settings.pairing_storage);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "homekit", enabled, pairing_storage: storage.trim() }, { onSuccess: onSaved });
  };
  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Home className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Native HomeKit Controller</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Pair HAP accessories directly over local IP or Bluetooth. Homebridge is not involved.</small></span>
      <input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Encrypted pairing store<input className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" value={storage} onChange={(event) => setStorage(event.target.value)} placeholder="data/homekit/controller.json" spellCheck={false} /></label>
    <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">This file contains Haven’s controller identity and accessory pairing keys. Keep it owner-readable and include it in encrypted backups.</p>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && !storage.trim())} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save HomeKit setup"}</button></div>
  </form>;
}
