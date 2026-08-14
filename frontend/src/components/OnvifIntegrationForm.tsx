import { Cctv, LoaderCircle, Plus, Radar, Radio, ShieldCheck, Trash2, Video } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useOnvifCameraDiscoveryQuery } from "../queries/useOnvifCameraDiscoveryQuery";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, OnvifCameraSettings } from "../types";

type CameraDraft = OnvifCameraSettings & { password: string };

export default function OnvifIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["onvif"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const discovery = useOnvifCameraDiscoveryQuery();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [discoveryEnabled, setDiscoveryEnabled] = useState(settings.discovery_enabled);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [eventPullSeconds, setEventPullSeconds] = useState(settings.event_pull_seconds);
  const [subscriptionSeconds, setSubscriptionSeconds] = useState(settings.subscription_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [ffmpegPath, setFfmpegPath] = useState(settings.ffmpeg_path);
  const [cameras, setCameras] = useState<CameraDraft[]>(() => settings.cameras.map((camera) => ({ ...camera, password: "" })));

  const add = () => setCameras((current) => [...current, { id: `onvif-${current.length + 1}`, name: "", device_service: "", username: "", password: "", password_configured: false, verify_tls: true, preferred_profile: "", events_enabled: true }]);
  const addCandidate = (candidate: { id: string; name: string; device_service: string }) => setCameras((current) => current.some((camera) => camera.id === candidate.id) ? current : [...current, { ...candidate, username: "", password: "", password_configured: false, verify_tls: candidate.device_service.startsWith("https://"), preferred_profile: "", events_enabled: true }]);
  const change = <K extends keyof CameraDraft>(index: number, field: K, value: CameraDraft[K]) => setCameras((current) => current.map((camera, candidate) => candidate === index ? { ...camera, [field]: value } : camera));
  const timingsValid = finiteBetween(scanSeconds, 15, 86_400) && finiteBetween(searchSeconds, 1, 10) && finiteBetween(pollSeconds, 5, 3_600) && finiteBetween(eventPullSeconds, 1, 25) && finiteBetween(subscriptionSeconds, 60, 3_600) && finiteBetween(timeoutSeconds, 2, 30) && eventPullSeconds < timeoutSeconds;
  const camerasValid = cameras.every((camera) => /^[a-zA-Z0-9_-]{1,80}$/.test(camera.id.trim()) && camera.name.trim().length > 0 && validService(camera.device_service) && ((camera.username.trim().length > 0) === (camera.password.length > 0 || camera.password_configured)));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "onvif",
      enabled,
      discovery_enabled: discoveryEnabled,
      scan_seconds: scanSeconds,
      search_seconds: searchSeconds,
      poll_seconds: pollSeconds,
      event_pull_seconds: eventPullSeconds,
      subscription_seconds: subscriptionSeconds,
      timeout_seconds: timeoutSeconds,
      ffmpeg_path: ffmpegPath,
      cameras: cameras.map((camera) => ({
        id: camera.id,
        name: camera.name,
        device_service: camera.device_service,
        username: camera.username,
        password: camera.password !== "" ? camera.password : camera.username === "" && camera.password_configured ? "" : null,
        verify_tls: camera.verify_tls,
        preferred_profile: camera.preferred_profile,
        events_enabled: camera.events_enabled,
      })),
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cctv className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Native ONVIF cameras</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover standards-compatible cameras, negotiate private local streams, receive motion events, and control PTZ without a vendor cloud.</small></span><input aria-label="Native ONVIF cameras" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>
    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Radar className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">WS-Discovery</b><small className="text-[8px] text-[var(--text-muted)]">Automatic local scan</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Radio className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">PullPoint events</b><small className="text-[8px] text-[var(--text-muted)]">Live motion state</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><ShieldCheck className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Private media</b><small className="text-[8px] text-[var(--text-muted)]">Credentials stay server-side</small></span></div></div>
    <label className="flex cursor-pointer items-center gap-3 rounded-xl border border-[var(--separator)] p-4"><Radar className="size-4 shrink-0 text-[var(--accent)]" /><span className="min-w-0 flex-1"><b className="block text-[11px]">Scan the LAN automatically</b><small className="mt-0.5 block text-[9px] leading-relaxed text-[var(--text-muted)]">Haven periodically searches the local multicast domain. Authentication is added only after you choose a camera.</small></span><input aria-label="Discover ONVIF cameras automatically" checked={discoveryEnabled} className="peer sr-only" onChange={(event) => setDiscoveryEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>
    <section className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">Nearby cameras</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Run an immediate standards-based scan, then add a result for credentials and profile selection.</p></div><button className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={discovery.isFetching} onClick={() => void discovery.refetch()} type="button">{discovery.isFetching ? <LoaderCircle className="size-3.5 animate-spin" /> : <Radar className="size-3.5" />}Scan now</button></div>
      {discovery.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">No ONVIF discovery responses arrived. You can still add the camera manually.</p>}
      {discovery.data && <div className="grid gap-2">{discovery.data.length ? discovery.data.map((candidate) => <button className="flex min-w-0 items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-left" key={candidate.id} onClick={() => addCandidate(candidate)} type="button"><Video className="size-4 shrink-0 text-[var(--accent)]" /><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{candidate.name}</b><small className="block truncate font-mono text-[8px] text-[var(--text-muted)]">{candidate.device_service}</small></span><Plus className="size-3.5 shrink-0" /></button>) : <p className="m-0 py-2 text-center text-[9px] text-[var(--text-muted)]">No cameras answered this scan.</p>}</div>}
    </section>
    <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">Configured cameras</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Each camera remains a normal Haven device after it is assigned to a room.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold" onClick={add} type="button"><Plus className="size-3.5" />Add camera</button></div>
    <div className="grid gap-3">{cameras.map((camera, index) => <fieldset className="grid min-w-0 gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={camera.id}><legend className="sr-only">ONVIF camera {index + 1}</legend><div className="flex items-center gap-3"><span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cctv className="size-3.5" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{camera.name || `Camera ${index + 1}`}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{camera.device_service || "Device service required"}</small></div><button aria-label={`Remove ${camera.name || `camera ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setCameras((current) => current.filter((_, candidate) => candidate !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`ONVIF camera ${index + 1} name`} className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" value={camera.name} onChange={(event) => change(index, "name", event.target.value)} /></label><label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`ONVIF camera ${index + 1} ID`} className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" value={camera.id} onChange={(event) => change(index, "id", event.target.value)} /></label></div>
      <label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Device service URL<input aria-label={`ONVIF camera ${index + 1} service`} className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder="http://10.0.0.20/onvif/device_service" value={camera.device_service} onChange={(event) => change(index, "device_service", event.target.value)} /></label>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Username<input aria-label={`ONVIF camera ${index + 1} username`} autoComplete="username" className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" value={camera.username} onChange={(event) => change(index, "username", event.target.value)} /></label><label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Password<input aria-label={`ONVIF camera ${index + 1} password`} autoComplete="new-password" className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" placeholder={camera.password_configured ? "Stored — leave blank to keep" : "Optional"} type="password" value={camera.password} onChange={(event) => change(index, "password", event.target.value)} /></label></div>
      <label className="grid min-w-0 gap-1.5 text-[9px] text-[var(--text-muted)]">Preferred profile token <span className="font-normal">optional</span><input aria-label={`ONVIF camera ${index + 1} profile`} className="min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" placeholder="Automatically choose the best H.264 profile" value={camera.preferred_profile} onChange={(event) => change(index, "preferred_profile", event.target.value)} /></label>
      <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="flex cursor-pointer items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-[10px]"><input aria-label={`ONVIF camera ${index + 1} verify TLS`} checked={camera.verify_tls} onChange={(event) => change(index, "verify_tls", event.target.checked)} type="checkbox" />Verify camera certificate</label><label className="flex cursor-pointer items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-[10px]"><input aria-label={`ONVIF camera ${index + 1} events`} checked={camera.events_enabled} onChange={(event) => change(index, "events_enabled", event.target.checked)} type="checkbox" />Stream motion and input events</label></div>
    </fieldset>)}</div>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Discovery, events, and media timing</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Rescan interval<input aria-label="ONVIF rescan interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={86_400} min={15} type="number" value={numberValue(scanSeconds)} onChange={(event) => setScanSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Search window<input aria-label="ONVIF search window" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={10} min={1} type="number" value={numberValue(searchSeconds)} onChange={(event) => setSearchSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">State interval<input aria-label="ONVIF poll interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3600} min={5} type="number" value={numberValue(pollSeconds)} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="ONVIF request timeout" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={30} min={2} type="number" value={numberValue(timeoutSeconds)} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Event long-poll<input aria-label="ONVIF event pull" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={25} min={1} type="number" value={numberValue(eventPullSeconds)} onChange={(event) => setEventPullSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Subscription lifetime<input aria-label="ONVIF subscription lifetime" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={3600} min={60} type="number" value={numberValue(subscriptionSeconds)} onChange={(event) => setSubscriptionSeconds(event.target.valueAsNumber)} /></label><label className="col-span-2 grid gap-1.5 text-[9px] text-[var(--text-muted)] max-sm:col-span-1">FFmpeg executable<input aria-label="ONVIF FFmpeg executable" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" value={ffmpegPath} onChange={(event) => setFfmpegPath(event.target.value)} /></label></div></details>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !timingsValid || !camerasValid || !ffmpegPath.trim()} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save camera setup"}</button></div>
  </form>;
}

function finiteBetween(value: number, minimum: number, maximum: number) {
  return Number.isFinite(value) && value >= minimum && value <= maximum;
}

function numberValue(value: number) {
  return Number.isFinite(value) ? value : "";
}

function validService(value: string) {
  try {
    const url = new URL(value);
    return (url.protocol === "http:" || url.protocol === "https:") && !url.username && !url.password;
  } catch {
    return false;
  }
}
