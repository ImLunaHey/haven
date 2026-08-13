import { Cast, LoaderCircle, MonitorPlay, RadioTower, ShieldCheck, Volume2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";
import IntegrationFeature from "./IntegrationFeature";

export default function GoogleCastIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["google_cast"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const valid = scanSeconds >= 10 && scanSeconds <= 86_400 && searchSeconds >= 1 && searchSeconds <= 10 && searchSeconds < scanSeconds;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "google_cast", enabled, scan_seconds: scanSeconds, search_seconds: searchSeconds }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cast className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Native Google Cast</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover local speakers and displays automatically, observe what is playing, and control media directly on your network.</small></span><input aria-label="Native Google Cast" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>
    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><IntegrationFeature icon={RadioTower} label="Automatic discovery" detail="mDNS on your LAN" /><IntegrationFeature icon={MonitorPlay} label="Playback aware" detail="App, title and progress" /><IntegrationFeature icon={Volume2} label="Local controls" detail="Play, pause and volume" /></div>
    <section className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><div className="flex gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><ShieldCheck className="size-4" /></span><div><h3 className="m-0 text-xs font-semibold">Zero setup on supported receivers</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Haven finds Chromecast, Google TV and Cast-enabled audio devices in the local multicast domain. Each receiver enters the normal device, event, history, automation and realtime pipeline.</p></div></div></section>
    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Discovery timing</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Rescan interval<input aria-label="Google Cast rescan interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={86_400} min={10} type="number" value={Number.isFinite(scanSeconds) ? scanSeconds : ""} onChange={(event) => setScanSeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">mDNS search window<input aria-label="Google Cast search window" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={10} min={1} type="number" value={Number.isFinite(searchSeconds) ? searchSeconds : ""} onChange={(event) => setSearchSeconds(event.target.valueAsNumber)} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Google Cast setup"}</button></div>
  </form>;
}
