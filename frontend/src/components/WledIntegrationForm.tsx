import { Lightbulb, LoaderCircle, Palette, Plus, Sparkles, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

type DeviceDraft = IntegrationSettings["wled"]["devices"][number];

export default function WledIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["wled"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [devices, setDevices] = useState<DeviceDraft[]>(settings.devices);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [reconnectSeconds, setReconnectSeconds] = useState(settings.reconnect_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const change = <K extends keyof DeviceDraft>(index: number, key: K, value: DeviceDraft[K]) => setDevices((current) => current.map((device, candidate) => candidate === index ? { ...device, [key]: value } : device));
  const add = () => {
    const number = devices.length + 1;
    setDevices((current) => [...current, { id: `wled-${number}`, name: `WLED ${number}`, base_url: "http://", verify_tls: true }]);
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "wled", enabled, poll_seconds: pollSeconds, reconnect_seconds: reconnectSeconds, timeout_seconds: timeoutSeconds, devices: devices.map(({ id, name, base_url, verify_tls }) => ({ id: id.trim(), name: name.trim(), base_url: base_url.trim(), verify_tls })) }, { onSuccess: onSaved });
  };
  const complete = devices.every((device) => device.id.trim() && device.name.trim() && /^https?:\/\/[^/]+\/?$/.test(device.base_url.trim()));

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Lightbulb className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct WLED controllers</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover segments and stream every change locally. Presets, effects, palettes, brightness and colour remain automation-ready.</small></span>
      <input aria-label="Direct WLED controllers" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Palette className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Palettes</b><small className="text-[8px] text-[var(--text-muted)]">Device catalogue</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Sparkles className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Effects</b><small className="text-[8px] text-[var(--text-muted)]">Per segment</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Lightbulb className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Presets</b><small className="text-[8px] text-[var(--text-muted)]">Scene actions</small></span></div>
    </div>

    <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">LED controllers</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Give each controller a DHCP reservation; its segments appear as separate devices.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold" onClick={add} type="button"><Plus className="size-3.5" />Add controller</button></div>
    {devices.length === 0 && <button className="grid min-h-28 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-center" onClick={add} type="button"><span><Lightbulb className="mx-auto mb-2 size-5 text-[var(--text-muted)]" /><b className="block text-xs">Connect your first WLED controller</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Connect directly over the local JSON API with no broker or cloud account.</small></span></button>}
    <div className="grid gap-3">{devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={`${device.id}-${index}`}><legend className="sr-only">WLED controller {index + 1}</legend>
      <div className="flex items-center gap-3"><span className="grid size-8 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Lightbulb className="size-3.5" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name || `WLED ${index + 1}`}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{device.base_url || "Local controller URL"}</small></div><button aria-label={`Remove ${device.name || `WLED ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setDevices((current) => current.filter((_, candidate) => candidate !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`WLED ${index + 1} name`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" value={device.name} onChange={(event) => change(index, "name", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`WLED ${index + 1} ID`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" value={device.id} onChange={(event) => change(index, "id", event.target.value)} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Local controller URL<input aria-label={`WLED ${index + 1} URL`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder="http://wled-tv.local" value={device.base_url} onChange={(event) => change(index, "base_url", event.target.value)} /></label>
      {device.base_url.startsWith("https://") && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input checked={device.verify_tls} onChange={(event) => change(index, "verify_tls", event.target.checked)} type="checkbox" />Verify the controller TLS certificate</label>}
    </fieldset>)}</div>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Live connection recovery</summary><div className="mt-4 grid grid-cols-3 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Safety poll<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3600} min={2} type="number" value={pollSeconds} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Reconnect delay<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={300} min={1} type="number" value={reconnectSeconds} onChange={(event) => setReconnectSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">HTTP timeout<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={60} min={1} type="number" value={timeoutSeconds} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!devices.length || !complete))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save WLED setup"}</button></div>
  </form>;
}
