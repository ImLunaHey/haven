import { Cpu, LoaderCircle, Plus, RadioTower, Trash2, Wifi } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useTpLinkDeviceDiscoveryQuery } from "../queries/useTpLinkDeviceDiscoveryQuery";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

type Settings = IntegrationSettings["tp_link"];
type DeviceDraft = Settings["devices"][number] & { password: string; draftKey: string };
let nextDraftKey = 0;
const draftKey = () => `tp-link-draft-${++nextDraftKey}`;

const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function TpLinkIntegrationForm({ settings, onCancel, onSaved }: { settings: Settings; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [discoveryEnabled, setDiscoveryEnabled] = useState(settings.discovery_enabled);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [devices, setDevices] = useState<DeviceDraft[]>(() => settings.devices.map((device) => ({ ...device, password: "", draftKey: draftKey() })));
  const discovery = useTpLinkDeviceDiscoveryQuery(enabled && discoveryEnabled);

  const changeDevice = <K extends keyof DeviceDraft>(index: number, key: K, value: DeviceDraft[K]) => setDevices((current) => current.map((device, item) => item === index ? { ...device, [key]: value } : device));
  const addDevice = () => setDevices((current) => [...current, { id: `tp-link-${current.length + 1}`, hardware_id: null, name: `TP-Link ${current.length + 1}`, host: "", protocol: "legacy", username: "", password: "", password_configured: false, draftKey: draftKey() }]);
  const addCandidate = (candidate: NonNullable<typeof discovery.data>[number]) => setDevices((current) => current.some((device) => device.id === candidate.id) ? current : [...current, { ...candidate, hardware_id: candidate.id, username: "", password: "", password_configured: false, draftKey: draftKey() }]);
  const complete = devices.every((device) => device.id.trim() && device.name.trim() && device.host.trim());

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "tp_link",
      enabled,
      discovery_enabled: discoveryEnabled,
      scan_seconds: scanSeconds,
      search_seconds: searchSeconds,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
      devices: devices.map(({ id, hardware_id, name, host, protocol, username, password }) => ({ id: id.trim(), hardware_id, name: name.trim(), host: host.trim(), protocol, username: username.trim(), password: password || null })),
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Wifi className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct TP-Link devices</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Connect compatible Kasa and Tapo plugs and lights over your LAN. Device credentials stay local.</small></span>
      <input aria-label="Direct TP-Link devices" className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
      <span aria-hidden="true" className="relative h-6 w-10 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <section className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <label className="flex items-center gap-3"><input aria-label="Discover TP-Link devices" type="checkbox" checked={discoveryEnabled} onChange={(event) => setDiscoveryEnabled(event.target.checked)} /><RadioTower className="size-4 text-[var(--accent)]" /><span className="flex-1"><b className="block text-[11px]">Discover compatible TP-Link devices</b><small className="text-[9px] text-[var(--text-muted)]">Local discovery finds supported legacy and encrypted Kasa/Tapo devices and follows verified address changes.</small></span></label>
      {discovery.isFetching && <p className="mt-3 text-[9px] text-[var(--text-muted)]">Searching the local network…</p>}
      {discovery.isError && <p className="mt-3 text-[9px] text-amber-600">Discovery is unavailable. Add the device manually using its reserved LAN address.</p>}
      {discovery.data?.map((candidate) => { const added = devices.some((device) => device.id === candidate.id); return <button className="mt-3 flex min-h-11 w-full items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-left disabled:opacity-60" disabled={added} key={candidate.id} onClick={() => addCandidate(candidate)} type="button"><Cpu className="size-4 text-[var(--accent)]" /><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{candidate.name}</b><small className="block truncate font-mono text-[8px] text-[var(--text-muted)]">{candidate.host}{candidate.model ? ` · ${candidate.model}` : ""}</small></span><span className="text-[9px] font-semibold text-[var(--accent)]">{added ? "Added" : "Use"}</span></button>; })}
    </section>

    <div className="flex items-center justify-between"><div><h3 className="m-0 text-xs font-semibold">Devices</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Haven verifies hardware identity before adopting a newly discovered LAN address.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold" onClick={addDevice} type="button"><Plus className="size-3.5" />Add device</button></div>
    {devices.length === 0 && <button className="grid min-h-24 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-xs" onClick={addDevice} type="button">Add your first Kasa or Tapo device</button>}
    <div className="grid gap-3">{devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={device.draftKey}>
      <legend className="sr-only">TP-Link device {index + 1}</legend>
      <div className="flex items-center gap-3"><Cpu className="size-4 text-[var(--accent)]" /><b className="min-w-0 flex-1 truncate text-[11px]">{device.name || `Device ${index + 1}`}</b><button aria-label={`Remove ${device.name || `device ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)]" onClick={() => setDevices((current) => current.filter((_, item) => item !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`TP-Link device ${index + 1} name`} className={inputClass} value={device.name} onChange={(event) => changeDevice(index, "name", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`TP-Link device ${index + 1} ID`} className={inputClass} value={device.id} onChange={(event) => changeDevice(index, "id", event.target.value)} /></label></div>
      {device.hardware_id && <p className="m-0 text-[8px] text-[var(--text-muted)]">Verified hardware identity · <span className="font-mono">{device.hardware_id}</span></p>}
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">LAN address<input aria-label={`TP-Link device ${index + 1} host`} className={inputClass} placeholder="192.168.1.42" value={device.host} onChange={(event) => changeDevice(index, "host", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Connection generation<select aria-label={`TP-Link device ${index + 1} protocol`} className={inputClass} value={device.protocol} onChange={(event) => changeDevice(index, "protocol", event.target.value)}><option value="legacy">Kasa legacy</option><option value="klap">Tapo/Kasa KLAP</option><option value="klap_v2">Tapo/Kasa KLAP v2</option></select></label></div>
      {device.protocol !== "legacy" && <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">TP-Link account email<input aria-label={`TP-Link device ${index + 1} username`} autoComplete="username" className={inputClass} value={device.username} onChange={(event) => changeDevice(index, "username", event.target.value)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">TP-Link account password {device.password_configured && <span className="font-normal text-[var(--success)]">Stored—leave blank to keep it</span>}<input aria-label={`TP-Link device ${index + 1} password`} autoComplete="new-password" className={inputClass} placeholder={device.password_configured ? "••••••••" : "Required"} type="password" value={device.password} onChange={(event) => changeDevice(index, "password", event.target.value)} /></label></div>}
    </fieldset>)}</div>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Discovery and connection limits</summary><div className="mt-4 grid grid-cols-2 gap-3"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Scan interval<input className={inputClass} min={15} max={3600} type="number" value={scanSeconds} onChange={(event) => setScanSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Search window<input className={inputClass} min={1} max={15} type="number" value={searchSeconds} onChange={(event) => setSearchSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Poll interval<input className={inputClass} min={5} max={3600} type="number" value={pollSeconds} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Request timeout<input className={inputClass} min={1} max={30} type="number" value={timeoutSeconds} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!devices.length || !complete))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save TP-Link setup"}</button></div>
  </form>;
}
