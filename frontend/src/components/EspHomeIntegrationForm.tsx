import { CircuitBoard, KeyRound, LoaderCircle, Plus, Radio, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

type DeviceDraft = IntegrationSettings["esphome"]["devices"][number] & { encryption_key: string };

export default function EspHomeIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["esphome"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [devices, setDevices] = useState<DeviceDraft[]>(settings.devices.map((device) => ({ ...device, encryption_key: "" })));
  const [reconnectSeconds, setReconnectSeconds] = useState(settings.reconnect_seconds);
  const [connectTimeoutSeconds, setConnectTimeoutSeconds] = useState(settings.connect_timeout_seconds);
  const change = <K extends keyof DeviceDraft>(index: number, key: K, value: DeviceDraft[K]) => setDevices((current) => current.map((device, candidate) => candidate === index ? { ...device, [key]: value } : device));
  const add = () => {
    const number = devices.length + 1;
    setDevices((current) => [...current, { id: `esphome-${number}`, name: `ESPHome ${number}`, host: "", port: 6053, encryption_key: "", encryption_key_configured: false }]);
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "esphome",
      enabled,
      reconnect_seconds: reconnectSeconds,
      connect_timeout_seconds: connectTimeoutSeconds,
      devices: devices.map(({ id, name, host, port, encryption_key }) => ({ id: id.trim(), name: name.trim(), host: host.trim(), port, encryption_key: encryption_key || null })),
    }, { onSuccess: onSaved });
  };
  const complete = devices.every((device) => device.id.trim() && device.name.trim() && device.host.trim() && device.port > 0 && device.port <= 65_535 && validEncryptionKey(device.encryption_key));

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Radio className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct ESPHome Native API</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover every entity on each node, stream changes immediately, and send commands locally without MQTT or Home Assistant.</small></span>
      <input aria-label="Direct ESPHome Native API" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">ESPHome nodes</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Use the node hostname or a DHCP-reserved address. Haven reconnects automatically.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold" onClick={add} type="button"><Plus className="size-3.5" />Add node</button></div>
    {devices.length === 0 && <button className="grid min-h-28 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-center" onClick={add} type="button"><span><CircuitBoard className="mx-auto mb-2 size-5 text-[var(--text-muted)]" /><b className="block text-xs">Connect your first ESPHome node</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Lights, climate, covers, media, alarms, sensors, and controls are discovered automatically.</small></span></button>}
    <div className="grid gap-3">{devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={`${device.id}-${index}`}><legend className="sr-only">ESPHome node {index + 1}</legend>
      <div className="flex items-center gap-3"><span className="grid size-8 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><CircuitBoard className="size-3.5" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name || `ESPHome ${index + 1}`}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{device.host ? `${device.host}:${device.port}` : "Native API endpoint"}</small></div><button aria-label={`Remove ${device.name || `ESPHome ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setDevices((current) => current.filter((_, candidate) => candidate !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`ESPHome ${index + 1} name`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" value={device.name} onChange={(event) => change(index, "name", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`ESPHome ${index + 1} ID`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" value={device.id} onChange={(event) => change(index, "id", event.target.value)} /></label></div>
      <div className="grid grid-cols-[minmax(0,1fr)_7rem] gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Hostname or IP<input aria-label={`ESPHome ${index + 1} host`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder="laundry-air.local" value={device.host} onChange={(event) => change(index, "host", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">API port<input aria-label={`ESPHome ${index + 1} port`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={65_535} min={1} type="number" value={device.port} onChange={(event) => change(index, "port", event.target.valueAsNumber)} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]"><span className="flex items-center gap-1.5"><KeyRound className="size-3" />API encryption key {device.encryption_key_configured && <span className="text-[var(--success)]">Stored</span>}</span><input aria-label={`ESPHome ${index + 1} encryption key`} autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder={device.encryption_key_configured ? "Leave blank to keep the stored key" : "Paste api.encryption.key, or leave blank for plaintext"} type="password" value={device.encryption_key} onChange={(event) => change(index, "encryption_key", event.target.value.trim())} />{device.encryption_key && !validEncryptionKey(device.encryption_key) && <small className="text-[var(--danger)]">The Native API key must decode to exactly 32 bytes.</small>}</label>
    </fieldset>)}</div>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Connection recovery</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Reconnect delay<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={300} min={1} type="number" value={reconnectSeconds} onChange={(event) => setReconnectSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Connect timeout<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={60} min={1} type="number" value={connectTimeoutSeconds} onChange={(event) => setConnectTimeoutSeconds(event.target.valueAsNumber)} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!devices.length || !complete))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save ESPHome setup"}</button></div>
  </form>;
}

function validEncryptionKey(value: string) {
  if (!value) return true;
  try {
    return atob(value).length === 32;
  } catch {
    return false;
  }
}
