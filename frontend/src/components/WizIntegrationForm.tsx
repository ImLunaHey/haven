import { Lightbulb, LoaderCircle, Palette, Plus, Radio, Trash2, Wifi } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

type DeviceDraft = IntegrationSettings["wiz"]["devices"][number];

export default function WizIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["wiz"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [devices, setDevices] = useState<DeviceDraft[]>(settings.devices);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const change = <K extends keyof DeviceDraft>(index: number, key: K, value: DeviceDraft[K]) => setDevices((current) => current.map((device, candidate) => candidate === index ? { ...device, [key]: value } : device));
  const add = () => {
    const number = devices.length + 1;
    setDevices((current) => [...current, { id: `wiz-${number}`, name: `WiZ light ${number}`, host: "", port: 38_899 }]);
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "wiz", enabled, poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds, devices: devices.map(({ id, name, host, port }) => ({ id: id.trim(), name: name.trim(), host: host.trim(), port })) }, { onSuccess: onSaved });
  };
  const complete = devices.every((device) => device.id.trim() && device.name.trim() && validIp(device.host.trim()) && device.port > 0 && device.port <= 65_535);

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Lightbulb className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct WiZ local control</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Control power, brightness, white temperature, full colour and built-in scenes over your LAN without the WiZ cloud.</small></span>
      <input aria-label="Direct WiZ local control" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Wifi className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">LAN only</b><small className="text-[8px] text-[var(--text-muted)]">No account</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Palette className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Full colour</b><small className="text-[8px] text-[var(--text-muted)]">RGB + white</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Radio className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Automation ready</b><small className="text-[8px] text-[var(--text-muted)]">Normal events</small></span></div></div>
    <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">WiZ lights</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Reserve every light’s address in DHCP before adding it here.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold" onClick={add} type="button"><Plus className="size-3.5" />Add light</button></div>
    {devices.length === 0 && <button className="grid min-h-28 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-center" onClick={add} type="button"><span><Lightbulb className="mx-auto mb-2 size-5 text-[var(--text-muted)]" /><b className="block text-xs">Add your first WiZ light</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Find its current IP in your router, then reserve it.</small></span></button>}
    <div className="grid gap-3">{devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={`${device.id}-${index}`}><legend className="sr-only">WiZ light {index + 1}</legend>
      <div className="flex items-center gap-3"><span className="grid size-8 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Lightbulb className="size-3.5" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name || `WiZ light ${index + 1}`}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{device.host ? `${device.host}:${device.port}` : "Local IP required"}</small></div><button aria-label={`Remove ${device.name || `WiZ light ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setDevices((current) => current.filter((_, candidate) => candidate !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`WiZ light ${index + 1} name`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" value={device.name} onChange={(event) => change(index, "name", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`WiZ light ${index + 1} ID`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" value={device.id} onChange={(event) => change(index, "id", event.target.value)} /></label></div>
      <div className="grid grid-cols-[minmax(0,1fr)_7rem] gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Reserved IP address<input aria-label={`WiZ light ${index + 1} host`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder="10.0.0.60" value={device.host} onChange={(event) => change(index, "host", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">UDP port<input aria-label={`WiZ light ${index + 1} port`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={65_535} min={1} type="number" value={device.port} onChange={(event) => change(index, "port", event.target.valueAsNumber)} /></label></div>
    </fieldset>)}</div>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Local polling</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">State interval<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3600} min={2} type="number" value={pollSeconds} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">UDP timeout<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={30} min={1} type="number" value={timeoutSeconds} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!devices.length || !complete))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save WiZ setup"}</button></div>
  </form>;
}

function validIp(value: string) {
  const parts = value.split(".");
  return parts.length === 4 && parts.every((part) => /^\d{1,3}$/.test(part) && Number(part) <= 255);
}
