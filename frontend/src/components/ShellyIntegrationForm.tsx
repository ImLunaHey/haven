import { Cpu, LoaderCircle, Plus, RadioTower, ShieldCheck, Trash2, Wifi } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useShellyDeviceDiscoveryQuery } from "../queries/useShellyDeviceDiscoveryQuery";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

type DeviceDraft = IntegrationSettings["shelly"]["devices"][number] & { password: string };

export default function ShellyIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["shelly"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const discovery = useShellyDeviceDiscoveryQuery();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [devices, setDevices] = useState<DeviceDraft[]>(settings.devices.map((device) => ({ ...device, password: "" })));

  const changeDevice = <K extends keyof DeviceDraft>(index: number, key: K, value: DeviceDraft[K]) => {
    setDevices((current) => current.map((device, deviceIndex) => deviceIndex === index ? { ...device, [key]: value } : device));
  };
  const addDevice = () => {
    const suffix = devices.length + 1;
    setDevices((current) => [...current, { id: `shelly-${suffix}`, name: `Shelly ${suffix}`, base_url: "http://", password: "", password_configured: false, verify_tls: true }]);
  };
  const addCandidate = (candidate: NonNullable<typeof discovery.data>[number]) => {
    setDevices((current) => current.some((device) => device.id === candidate.id)
      ? current
      : [...current, {
        id: candidate.id,
        name: candidate.name,
        base_url: candidate.base_url,
        password: "",
        password_configured: false,
        verify_tls: true,
      }]);
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "shelly",
      enabled,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
      devices: devices.map(({ id, name, base_url, password, verify_tls }) => ({
        id: id.trim(), name: name.trim(), base_url: base_url.trim(),
        password: password ? password : null, verify_tls,
      })),
    }, { onSuccess: onSaved });
  };
  const complete = devices.every((device) => device.id.trim() && device.name.trim() && /^https?:\/\/[^/]+\/?$/.test(device.base_url.trim()));

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Wifi className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Native Shelly</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Connect Gen1, Gen2, Gen3 and Gen4 devices directly over local REST, CoIoT, RPC and WebSocket protocols. No cloud or bridge is involved.</small></span>
      <input aria-label="Native Shelly" className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <section className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div className="flex items-center gap-3"><RadioTower className={`size-4 text-[var(--accent)] ${discovery.isFetching ? "animate-pulse" : ""}`} /><div className="min-w-0 flex-1"><b className="block text-[11px]">Nearby Shelly devices</b><small className="text-[9px] text-[var(--text-muted)]">Automatic local mDNS discovery · updates live</small></div><span className="text-[9px] font-semibold text-[var(--text-muted)]">{discovery.data?.length ?? 0} found</span></div>
      {discovery.isError && <p className="mb-0 mt-3 text-[9px] text-amber-600">Discovery is temporarily unavailable. You can still add a device manually.</p>}
      {discovery.data?.map((candidate) => {
        const added = devices.some((device) => device.id === candidate.id);
        return <button aria-label={`${added ? "Added" : "Use"} ${candidate.name}`} className="mt-3 flex min-h-11 w-full items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-left disabled:opacity-60" disabled={added} key={candidate.id} onClick={() => addCandidate(candidate)} type="button"><span className="grid size-7 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><RadioTower className="size-3.5" /></span><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{candidate.name}</b><small className="block truncate font-mono text-[8px] text-[var(--text-muted)]">{candidate.base_url}{candidate.model ? ` · ${candidate.model}` : ""}</small></span>{candidate.generation && <span className="rounded bg-[var(--surface-muted)] px-1.5 py-1 text-[8px] font-semibold text-[var(--text-muted)]">Gen {candidate.generation}</span>}<span className="text-[9px] font-semibold text-[var(--accent)]">{added ? "Added" : "Use"}</span></button>;
      })}
    </section>

    <div className="flex items-center justify-between gap-3">
      <div><h3 className="m-0 text-xs font-semibold">Devices</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Use each device’s reserved LAN address or local DNS name.</p></div>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold" onClick={addDevice} type="button"><Plus className="size-3.5" />Add device</button>
    </div>

    {devices.length === 0 ? <button className="grid min-h-28 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-center" onClick={addDevice} type="button"><span><Cpu className="mx-auto mb-2 size-5 text-[var(--text-muted)]" /><b className="block text-xs">Add your first Shelly</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Relays, lights, covers, sensors and energy meters are detected automatically.</small></span></button> : null}

    <div className="grid gap-3">
      {devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={`${device.id}-${index}`}>
        <legend className="sr-only">Shelly device {index + 1}</legend>
        <div className="flex items-center gap-3"><span className="grid size-8 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cpu className="size-3.5" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name || `Shelly ${index + 1}`}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{device.base_url || "Local RPC address"}</small></div><button aria-label={`Remove ${device.name || `Shelly ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setDevices((current) => current.filter((_, deviceIndex) => deviceIndex !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
        <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
          <label className="grid gap-1.5 text-[9px] font-medium text-[var(--text-muted)]">Display name<input aria-label={`Shelly ${index + 1} name`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" value={device.name} onChange={(event) => changeDevice(index, "name", event.target.value)} /></label>
          <label className="grid gap-1.5 text-[9px] font-medium text-[var(--text-muted)]">Stable ID<input aria-label={`Shelly ${index + 1} ID`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]" value={device.id} onChange={(event) => changeDevice(index, "id", event.target.value)} spellCheck={false} /></label>
        </div>
        <label className="grid gap-1.5 text-[9px] font-medium text-[var(--text-muted)]">Local device URL<input aria-label={`Shelly ${index + 1} URL`} className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]" placeholder="http://10.0.0.42" value={device.base_url} onChange={(event) => changeDevice(index, "base_url", event.target.value)} spellCheck={false} /></label>
        <label className="grid gap-1.5 text-[9px] font-medium text-[var(--text-muted)]">Device password {device.password_configured && <span className="font-normal text-[var(--success)]">Stored—leave blank to keep it</span>}<input aria-label={`Shelly ${index + 1} password`} autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" placeholder={device.password_configured ? "••••••••" : "Optional"} type="password" value={device.password} onChange={(event) => changeDevice(index, "password", event.target.value)} /></label>
        {device.base_url.startsWith("https://") && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input checked={device.verify_tls} onChange={(event) => changeDevice(index, "verify_tls", event.target.checked)} type="checkbox" /><ShieldCheck className="size-3.5" />Verify the device TLS certificate</label>}
      </fieldset>)}
    </div>

    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Polling and connection limits</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">State poll interval<input aria-label="Shelly poll interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3600} min={2} type="number" value={pollSeconds} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="Shelly request timeout" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={60} min={1} type="number" value={timeoutSeconds} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} /></label></div></details>

    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!devices.length || !complete))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Shelly setup"}</button></div>
  </form>;
}
