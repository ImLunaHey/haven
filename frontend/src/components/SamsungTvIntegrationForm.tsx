import { KeyRound, LoaderCircle, Plus, RadioTower, RefreshCw, Trash2, Tv, Wifi } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useAuthorizeSamsungTv } from "../queries/useAuthorizeSamsungTv";
import { useForgetSamsungTvAuthorization } from "../queries/useForgetSamsungTvAuthorization";
import { useSamsungTvDevicesQuery } from "../queries/useSamsungTvDevicesQuery";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, SamsungTvDeviceSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function SamsungTvIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["samsung_tv"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const discovered = useSamsungTvDevicesQuery(settings.enabled);
  const authorize = useAuthorizeSamsungTv();
  const forget = useForgetSamsungTvAuthorization();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [discoveryEnabled, setDiscoveryEnabled] = useState(settings.discovery_enabled);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [tokenStorage, setTokenStorage] = useState(settings.token_storage);
  const [devices, setDevices] = useState<SamsungTvDeviceSettings[]>(settings.devices);
  const uniqueIds = new Set(devices.map(({ id }) => id.trim().toLowerCase()));
  const uniqueHosts = new Set(devices.map(({ host }) => host.trim().toLowerCase()));
  const valid = tokenStorage.trim().length > 0
    && scanSeconds >= 10 && scanSeconds <= 86_400
    && searchSeconds >= 1 && searchSeconds <= 10 && searchSeconds < scanSeconds
    && timeoutSeconds >= 1 && timeoutSeconds <= 60
    && uniqueIds.size === devices.length && uniqueHosts.size === devices.length
    && devices.every(({ id, name, host, port }) => /^[A-Za-z0-9_-]{1,80}$/.test(id.trim()) && name.trim() && host.trim() && [0, 8001, 8002].includes(port));

  const changeDevice = (index: number, change: Partial<SamsungTvDeviceSettings>) => {
    setDevices((current) => current.map((device, itemIndex) => itemIndex === index ? { ...device, ...change } : device));
  };
  const addDevice = () => setDevices((current) => [...current, { id: `samsung-tv-${current.length + 1}`, name: "Samsung TV", host: "", port: 8002, mac: "" }]);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "samsung_tv",
      enabled,
      discovery_enabled: discoveryEnabled,
      scan_seconds: scanSeconds,
      search_seconds: searchSeconds,
      timeout_seconds: timeoutSeconds,
      token_storage: tokenStorage.trim(),
      devices: devices.map((device) => ({ ...device, id: device.id.trim(), name: device.name.trim(), host: device.host.trim(), mac: device.mac.trim() })),
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Tv className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct Samsung TV control</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover supported televisions, pair privately, launch applications, and use power, playback, volume, and remote controls over your local network.</small></span>
      <input aria-label="Direct Samsung TV control" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><RadioTower className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Automatic</b><small className="text-[8px] text-[var(--text-muted)]">Local discovery</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Private pairing</b><small className="text-[8px] text-[var(--text-muted)]">Tokens stay on Haven</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Wifi className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Local control</b><small className="text-[8px] text-[var(--text-muted)]">Remote and applications</small></span></div>
    </div>

    {settings.enabled && <section aria-label="Discovered Samsung TVs" className="overflow-hidden rounded-xl border border-[var(--separator)]">
      <div className="flex items-center justify-between gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span><b className="block text-xs">Discovered televisions</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Accept the pairing prompt shown on the television.</small></span><button aria-label="Refresh Samsung TVs" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface)]" disabled={discovered.isFetching} onClick={() => void discovered.refetch()} type="button"><RefreshCw className={`size-3.5 ${discovered.isFetching ? "animate-spin" : ""}`} /></button></div>
      <div className="grid gap-2 p-3">
        {(discovered.data ?? []).map((device) => <article className="flex items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3" key={device.address}><span className={`size-2 shrink-0 rounded-full ${device.power_on ? "bg-emerald-500" : "bg-[var(--separator-strong)]"}`} /><span className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{device.model ?? "Samsung TV"} · {device.host}{device.applications.length ? ` · ${device.applications.length} apps` : ""}</small></span><button className="min-h-9 shrink-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[9px] font-semibold" disabled={authorize.isPending || forget.isPending} onClick={() => (device.authorized ? forget : authorize).mutate({ address: device.address })} type="button">{device.authorized ? "Forget pairing" : "Allow control"}</button></article>)}
        {!discovered.isPending && !(discovered.data?.length) && <p className="m-0 px-3 py-5 text-center text-[10px] text-[var(--text-muted)]">No television has answered discovery yet. You can add a fixed local address below.</p>}
      </div>
    </section>}

    <section className="grid gap-3" aria-label="Manual Samsung TVs">
      <div className="flex items-center justify-between gap-3"><span><b className="block text-xs">Fixed addresses</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">Optional entries for televisions discovery cannot reach.</small></span><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[9px] font-semibold" onClick={addDevice} type="button"><Plus className="size-3.5" />Add television</button></div>
      {devices.map((device, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={`${device.id}-${index}`}>
        <legend className="sr-only">Samsung TV {index + 1}</legend>
        <div className="grid grid-cols-[1fr_1fr_auto] gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Name<input aria-label={`Samsung TV ${index + 1} name`} className={inputClass} onChange={(event) => changeDevice(index, { name: event.target.value })} value={device.name} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`Samsung TV ${index + 1} id`} className={inputClass} onChange={(event) => changeDevice(index, { id: event.target.value })} value={device.id} /></label><button aria-label={`Remove Samsung TV ${index + 1}`} className="mt-4 grid size-10 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface)] text-[var(--danger)] max-sm:mt-0" onClick={() => setDevices((current) => current.filter((_, itemIndex) => itemIndex !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
        <div className="grid grid-cols-[1fr_100px_1fr] gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Local host<input aria-label={`Samsung TV ${index + 1} host`} className={inputClass} placeholder="10.0.0.42 or tv.local" onChange={(event) => changeDevice(index, { host: event.target.value })} value={device.host} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Port<select aria-label={`Samsung TV ${index + 1} port`} className={inputClass} onChange={(event) => changeDevice(index, { port: Number(event.target.value) })} value={device.port}><option value={0}>Auto</option><option value={8002}>8002</option><option value={8001}>8001</option></select></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">MAC address <span className="sr-only">optional</span><input aria-label={`Samsung TV ${index + 1} MAC address`} className={inputClass} placeholder="Optional, for wake" onChange={(event) => changeDevice(index, { mac: event.target.value })} value={device.mac} /></label></div>
      </fieldset>)}
    </section>

    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Discovery, requests, and private storage</summary><div className="mt-4 grid gap-3"><label className="flex items-center justify-between gap-3 rounded-lg bg-[var(--surface)] p-3 text-[10px] font-medium">Automatic discovery<input aria-label="Automatic Samsung TV discovery" checked={discoveryEnabled} onChange={(event) => setDiscoveryEnabled(event.target.checked)} type="checkbox" /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Private token store<input aria-label="Samsung TV token store" className={inputClass} onChange={(event) => setTokenStorage(event.target.value)} value={tokenStorage} /></label><div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Rescan interval<input aria-label="Samsung TV rescan interval" className={inputClass} max={86_400} min={10} onChange={(event) => setScanSeconds(event.target.valueAsNumber)} type="number" value={scanSeconds} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Search window<input aria-label="Samsung TV search window" className={inputClass} max={10} min={1} onChange={(event) => setSearchSeconds(event.target.valueAsNumber)} type="number" value={searchSeconds} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="Samsung TV request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div></div></details>

    {(authorize.isError || forget.isError || update.isError) && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{authorize.error?.message ?? forget.error?.message ?? update.error?.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Samsung TV setup"}</button></div>
  </form>;
}
