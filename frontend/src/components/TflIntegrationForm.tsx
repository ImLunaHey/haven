import { KeyRound, LoaderCircle, TrainFront } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import { hasTflModeLines, setTflModeLines, TFL_MODES, type TflMode } from "../tflModes";
import type { IntegrationSettings } from "../types";
import { readNumberInput } from "../utils/inputNumbers";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function TflIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["tfl"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [lineIds, setLineIds] = useState(settings.line_ids);
  const [appKey, setAppKey] = useState("");
  const [clearKey, setClearKey] = useState(false);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const validLines = lineIds.length > 0 && lineIds.length <= 24 && lineIds.every((line) => /^[a-z0-9-]{1,50}$/.test(line)) && new Set(lineIds).size === lineIds.length;
  const valid = (!enabled || validLines) && pollSeconds >= 15 && pollSeconds <= 300;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "tfl",
      enabled,
      app_key: appKey.trim() || (clearKey ? "" : null),
      line_ids: lineIds,
      poll_seconds: pollSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><TrainFront className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Show live London rail</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Add estimated trains and line status to World using TfL's Unified API.</small></span><input aria-label="Show live London rail" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><TrainFront className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Live estimates</b><small className="text-[8px] text-[var(--text-muted)]">Smooth route interpolation</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><TrainFront className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Line status</b><small className="text-[8px] text-[var(--text-muted)]">Disruptions and reasons</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Key optional</b><small className="text-[8px] text-[var(--text-muted)]">Stored but never returned</small></span></div></div>

    <fieldset className="grid gap-3 border-0 p-0">
      <legend className="mb-1 text-xs font-semibold">Services</legend>
      <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Choose which TfL networks Haven fetches and displays. You can temporarily hide any of them from the World map too.</p>
      <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
        {TFL_MODES.map((mode) => <ModeToggle checked={hasTflModeLines(lineIds, mode)} key={mode.id} mode={mode} onChange={(checked) => setLineIds((current) => setTflModeLines(current, mode, checked))} />)}
      </div>
    </fieldset>

    <section aria-labelledby="tfl-key-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><div><b className="block text-xs" id="tfl-key-title">TfL application key</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">The live API currently works without a key. A registered key is recommended for sustained use.</p></div><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Application key<input aria-label="TfL application key" autoComplete="off" className={inputClass} disabled={clearKey} onChange={(event) => setAppKey(event.target.value)} placeholder={settings.app_key_configured ? "Stored securely — enter only to replace" : "Optional application key"} type="password" value={appKey} /></label>{settings.app_key_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored TfL application key" checked={clearKey} onChange={(event) => { setClearKey(event.target.checked); if (event.target.checked) setAppKey(""); }} type="checkbox" />Remove the stored key</label>}</section>

    <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Refresh interval (seconds)<input aria-label="TfL refresh interval" className={inputClass} max={300} min={15} onChange={(event) => setPollSeconds(readNumberInput(event.currentTarget, pollSeconds))} type="number" value={pollSeconds} /><small>TfL predictions can change within 30 seconds. The default balances freshness and request volume.</small></label>

    {!valid && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">Choose at least one service when TfL is enabled and use a refresh interval from 15 to 300 seconds.</p>}
    {update.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{update.error instanceof Error ? update.error.message : "Could not save TfL settings."}</p>}
    <footer className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="button" onClick={onCancel} type="button">Cancel</button><button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] min-w-28" disabled={!valid || update.isPending} type="submit">{update.isPending ? <><LoaderCircle className="size-3.5 animate-spin" />Saving…</> : "Save TfL"}</button></footer>
  </form>;
}

function ModeToggle({ checked, mode, onChange }: { checked: boolean; mode: TflMode; onChange: (checked: boolean) => void }) {
  return <label className="flex cursor-pointer items-center gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><span className="min-w-0 flex-1"><b className="block text-[10px]">{mode.label}</b><small className="mt-0.5 block text-[8px] leading-relaxed text-[var(--text-muted)]">{mode.description}</small></span><input aria-label={`Enable ${mode.label}`} checked={checked} className="peer sr-only" onChange={(event) => onChange(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-5 w-9 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-4 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>;
}
