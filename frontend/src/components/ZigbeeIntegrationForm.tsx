import { LoaderCircle, Network, RadioTower } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

export default function ZigbeeIntegrationForm({
  settings,
  onCancel,
  onSaved,
}: {
  settings: IntegrationSettings["zigbee"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [transport, setTransport] = useState(settings.transport);
  const [channel, setChannel] = useState(settings.channel);
  const fieldClass = "min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none transition focus:border-[var(--accent)]";

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate(
      { integration: "zigbee", enabled, transport: transport.trim(), channel },
      { onSuccess: onSaved },
    );
  };

  return (
    <form className="grid gap-5 p-5" onSubmit={submit}>
      <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><RadioTower className="size-4.5" /></span>
        <span className="min-w-0 flex-1"><b className="block text-xs">Native Zigbee controller</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Haven owns the radio and network directly. Zigbee2MQTT is not required.</small></span>
        <input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
        <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
      </label>

      <div className="grid gap-3">
        <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">
          Coordinator connection
          <input className={fieldClass} required={enabled} value={transport} onChange={(event) => setTransport(event.target.value)} placeholder="tcp://10.0.0.20:6638" spellCheck={false} />
        </label>
        <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">
          Zigbee channel
          <select className={fieldClass} value={channel} onChange={(event) => setChannel(Number(event.target.value))}>
            {Array.from({ length: 16 }, (_, index) => index + 11).map((value) => <option key={value} value={value}>{value}</option>)}
          </select>
        </label>
      </div>

      <div className="flex gap-3 rounded-xl bg-[var(--accent-soft)] p-4 text-[10px] leading-relaxed text-[var(--text-muted)]">
        <Network className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" />
        For the SLZB-MR1, give Haven the EFR32/EZSP radio endpoint and reserve its IP in UniFi. One application must own the radio at a time.
      </div>

      {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4">
        <button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button>
        <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && !transport.trim())} type="submit">
          {update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Zigbee setup"}
        </button>
      </div>
    </form>
  );
}
