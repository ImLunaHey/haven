import { LoaderCircle, TrainFront } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";
import { readNumberInput } from "../utils/inputNumbers";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function RailIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["rail"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [eurostarEnabled, setEurostarEnabled] = useState(settings.eurostar_enabled);
  const [sncfEnabled, setSncfEnabled] = useState(settings.sncf_enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [staticRefreshHours, setStaticRefreshHours] = useState(settings.static_refresh_hours);
  const valid = pollSeconds >= 15 && pollSeconds <= 300 && staticRefreshHours >= 1 && staticRefreshHours <= 168;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "rail",
      eurostar_enabled: eurostarEnabled,
      sncf_enabled: sncfEnabled,
      poll_seconds: pollSeconds,
      static_refresh_hours: staticRefreshHours,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <div><p className="m-0 text-[10px] leading-relaxed text-[var(--text-muted)]">Official GTFS schedules are combined with GTFS-Realtime delays to estimate train positions. No account or API key is required.</p></div>
    <div className="grid gap-3">
      <ProviderToggle checked={eurostarEnabled} description="International services between London and continental Europe" label="Eurostar" onChange={setEurostarEnabled} />
      <ProviderToggle checked={sncfEnabled} description="TGV, Intercités and TER services across France" label="SNCF" onChange={setSncfEnabled} />
    </div>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Live refresh (seconds)<input aria-label="European rail live refresh interval" className={inputClass} max={300} min={15} onChange={(event) => setPollSeconds(readNumberInput(event.currentTarget, pollSeconds))} type="number" value={pollSeconds} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Schedule refresh (hours)<input aria-label="European rail schedule refresh interval" className={inputClass} max={168} min={1} onChange={(event) => setStaticRefreshHours(readNumberInput(event.currentTarget, staticRefreshHours))} type="number" value={staticRefreshHours} /></label>
    </div>
    {!valid && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">Use 15–300 seconds for live data and 1–168 hours for schedules.</p>}
    {update.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{update.error instanceof Error ? update.error.message : "Could not save European rail settings."}</p>}
    <footer className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="button" onClick={onCancel} type="button">Cancel</button><button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] min-w-28" disabled={!valid || update.isPending} type="submit">{update.isPending ? <><LoaderCircle className="size-3.5 animate-spin" />Saving…</> : "Save rail feeds"}</button></footer>
  </form>;
}

function ProviderToggle({ checked, description, label, onChange }: { checked: boolean; description: string; label: string; onChange: (checked: boolean) => void }) {
  return <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><TrainFront className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">{label}</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">{description}</small></span><input aria-label={`Enable ${label}`} checked={checked} className="peer sr-only" onChange={(event) => onChange(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>;
}
