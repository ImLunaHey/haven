import { Trash2 } from "lucide-react";
import type { CapabilityKind, SnmpCapabilitySettings, SnmpValueType, SnmpWriteType } from "../types";

const fieldClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]";
const commonKinds: Array<{ value: CapabilityKind; label: string }> = [
  { value: "raw", label: "Generic reading" },
  { value: "switch", label: "Switch" },
  { value: "temperature", label: "Temperature" },
  { value: "humidity", label: "Humidity" },
  { value: "power", label: "Power" },
  { value: "energy", label: "Energy" },
  { value: "voltage", label: "Voltage" },
  { value: "current", label: "Current" },
  { value: "frequency", label: "Frequency" },
  { value: "battery", label: "Battery" },
  { value: "load_percentage", label: "Load percentage" },
  { value: "uptime", label: "Uptime" },
  { value: "connectivity", label: "Connectivity" },
  { value: "text", label: "Text" },
];

export default function SnmpCapabilityEditor({
  capability,
  deviceIndex,
  index,
  onChange,
  onRemove,
}: {
  capability: SnmpCapabilitySettings;
  deviceIndex: number;
  index: number;
  onChange: (capability: SnmpCapabilitySettings) => void;
  onRemove: () => void;
}) {
  const label = `SNMP device ${deviceIndex + 1} capability ${index + 1}`;
  const set = <K extends keyof SnmpCapabilitySettings>(key: K, value: SnmpCapabilitySettings[K]) => onChange({ ...capability, [key]: value });
  const setCommand = (enabled: boolean) => set("command", enabled ? { oid: null, value_type: "integer", true_value: capability.value_type === "boolean" ? "1" : null, false_value: capability.value_type === "boolean" ? "2" : null } : null);
  return <fieldset className="grid min-w-0 gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
    <legend className="px-1 text-[10px] font-semibold">Capability {index + 1}</legend>
    <div className="grid min-w-0 grid-cols-[1fr_1fr_auto] gap-2 max-sm:grid-cols-1">
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Name<input aria-label={`${label} name`} className={fieldClass} value={capability.name} onChange={(event) => set("name", event.target.value)} /></label>
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Home capability<input aria-label={`${label} kind`} className={fieldClass} list="snmp-capability-kinds" value={capability.kind} onChange={(event) => set("kind", event.target.value as CapabilityKind)} /><datalist id="snmp-capability-kinds">{commonKinds.map((kind) => <option key={kind.value} value={kind.value}>{kind.label}</option>)}</datalist></label>
      <button aria-label={`Remove ${label}`} className="mt-4 grid size-10 place-items-center rounded-lg border border-[var(--separator)] text-[var(--danger)] max-sm:mt-0" onClick={onRemove} type="button"><Trash2 className="size-4" /></button>
    </div>
    <div className="grid min-w-0 grid-cols-[2fr_1fr_0.7fr] gap-2 max-sm:grid-cols-1">
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Object identifier<input aria-label={`${label} OID`} className={`${fieldClass} font-mono`} placeholder="1.3.6.1.2.1…" value={capability.oid} onChange={(event) => set("oid", event.target.value)} /></label>
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Value type<select aria-label={`${label} value type`} className={fieldClass} value={capability.value_type} onChange={(event) => set("value_type", event.target.value as SnmpValueType)}><option value="number">Number</option><option value="boolean">Boolean</option><option value="text">Text</option></select></label>
      <label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Unit<input aria-label={`${label} unit`} className={fieldClass} placeholder="W, %, °C" value={capability.unit ?? ""} onChange={(event) => set("unit", event.target.value || null)} /></label>
    </div>
    {capability.value_type === "number" && <div className="grid grid-cols-2 gap-2"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Scale<input aria-label={`${label} scale`} className={fieldClass} type="number" value={capability.scale} onChange={(event) => set("scale", event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Offset<input aria-label={`${label} offset`} className={fieldClass} type="number" value={capability.offset} onChange={(event) => set("offset", event.target.valueAsNumber)} /></label></div>}
    {capability.value_type === "boolean" && <div className="grid grid-cols-2 gap-2"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Raw true value<input aria-label={`${label} true value`} className={fieldClass} value={capability.true_value ?? ""} onChange={(event) => set("true_value", event.target.value || null)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Raw false value<input aria-label={`${label} false value`} className={fieldClass} value={capability.false_value ?? ""} onChange={(event) => set("false_value", event.target.value || null)} /></label></div>}
    {capability.value_type === "text" && <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Allowed values <span>(optional, comma separated)</span><input aria-label={`${label} options`} className={fieldClass} placeholder="online, standby, fault" value={capability.options.join(", ")} onChange={(event) => set("options", event.target.value.split(",").map((option) => option.trim()).filter(Boolean))} /></label>}
    <label className="flex items-center gap-2 text-[9px] font-medium"><input aria-label={`${label} writable`} checked={capability.command !== null} onChange={(event) => setCommand(event.target.checked)} type="checkbox" />Allow local SET commands</label>
    {capability.command && <div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Write OID <span>(blank uses state OID)</span><input aria-label={`${label} write OID`} className={`${fieldClass} font-mono`} value={capability.command.oid ?? ""} onChange={(event) => set("command", { ...capability.command!, oid: event.target.value || null })} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Wire type<select aria-label={`${label} write type`} className={fieldClass} value={capability.command.value_type} onChange={(event) => set("command", { ...capability.command!, value_type: event.target.value as SnmpWriteType })}><option value="integer">INTEGER</option><option value="integer32">Integer32</option><option value="unsigned32">Unsigned32</option><option value="counter32">Counter32</option><option value="counter64">Counter64</option><option value="gauge32">Gauge32</option><option value="time_ticks">TimeTicks</option><option value="ip_address">IP address</option><option value="object_identifier">Object identifier</option><option value="octet_string">Octet string</option><option value="opaque">Opaque bytes</option></select></label>{capability.value_type === "boolean" && <><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">SET true<input aria-label={`${label} set true`} className={fieldClass} value={capability.command.true_value ?? ""} onChange={(event) => set("command", { ...capability.command!, true_value: event.target.value || null })} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">SET false<input aria-label={`${label} set false`} className={fieldClass} value={capability.command.false_value ?? ""} onChange={(event) => set("command", { ...capability.command!, false_value: event.target.value || null })} /></label></>}</div>}
  </fieldset>;
}
