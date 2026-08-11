import { Trash2 } from "lucide-react";
import type { SnmpTrackerSettings } from "../types";

const fieldClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]";

export default function SnmpTrackerEditor({ tracker, deviceIndex, index, onChange, onRemove }: {
  tracker: SnmpTrackerSettings;
  deviceIndex: number;
  index: number;
  onChange: (tracker: SnmpTrackerSettings) => void;
  onRemove: () => void;
}) {
  const label = `SNMP device ${deviceIndex + 1} presence target ${index + 1}`;
  const set = <K extends keyof SnmpTrackerSettings>(key: K, value: SnmpTrackerSettings[K]) => onChange({ ...tracker, [key]: value });
  return <fieldset className="grid min-w-0 gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
    <legend className="px-1 text-[10px] font-semibold">Presence target {index + 1}</legend>
    <div className="grid min-w-0 grid-cols-[1fr_1fr_auto] gap-2 max-sm:grid-cols-1">
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Name<input aria-label={`${label} name`} className={fieldClass} value={tracker.name} onChange={(event) => set("name", event.target.value)} /></label>
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`${label} ID`} className={`${fieldClass} font-mono`} value={tracker.id} onChange={(event) => set("id", event.target.value)} /></label>
      <button aria-label={`Remove ${label}`} className="mt-4 grid size-10 place-items-center rounded-lg border border-[var(--separator)] text-[var(--danger)] max-sm:mt-0" onClick={onRemove} type="button"><Trash2 className="size-4" /></button>
    </div>
    <div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1">
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">MAC-table base OID<input aria-label={`${label} base OID`} className={`${fieldClass} font-mono`} placeholder="1.3.6.1.2.1.4.22.1.2" value={tracker.base_oid} onChange={(event) => set("base_oid", event.target.value)} /></label>
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Target MAC address<input aria-label={`${label} MAC address`} className={`${fieldClass} font-mono`} placeholder="00:11:22:aa:bb:cc" value={tracker.mac} onChange={(event) => set("mac", event.target.value)} /></label>
    </div>
  </fieldset>;
}
