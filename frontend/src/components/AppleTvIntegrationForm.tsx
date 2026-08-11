import { HardDrive, LoaderCircle, RadioTower, ShieldCheck, Speaker, Tv } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useAppleTvControllerQuery } from "../queries/useAppleTvControllerQuery";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";
import AppleTvDeviceCard from "./AppleTvDeviceCard";

export default function AppleTvIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["apple_tv"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const controller = useAppleTvControllerQuery();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pythonCommand, setPythonCommand] = useState(settings.python_command);
  const [helperScript, setHelperScript] = useState(settings.helper_script);
  const [storagePath, setStoragePath] = useState(settings.storage_path);
  const [scanSeconds, setScanSeconds] = useState(settings.scan_seconds);
  const [searchSeconds, setSearchSeconds] = useState(settings.search_seconds);
  const valid = pythonCommand.trim() && helperScript.trim() && storagePath.trim() && scanSeconds >= 10 && scanSeconds <= 86_400 && searchSeconds >= 1 && searchSeconds <= 30 && searchSeconds < scanSeconds;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "apple_tv", enabled, python_command: pythonCommand.trim(), helper_script: helperScript.trim(), storage_path: storagePath.trim(), scan_seconds: scanSeconds, search_seconds: searchSeconds });
  };

  const state = controller.data;
  return (
    <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
      <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Tv className="size-4.5" /></span>
        <span className="min-w-0 flex-1"><b className="block text-xs">Native Apple TV and HomePod</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Automatic Bonjour discovery, push media state, application launch, playback, volume, power, and the complete local remote.</small></span>
        <input aria-label="Native Apple TV and HomePod" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
        <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
      </label>

      <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
        <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><RadioTower className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Automatic</b><small className="text-[8px] text-[var(--text-muted)]">Bonjour discovery</small></span></div>
        <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><ShieldCheck className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Private</b><small className="text-[8px] text-[var(--text-muted)]">Local pairing keys</small></span></div>
        <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Speaker className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Push state</b><small className="text-[8px] text-[var(--text-muted)]">TV and HomePod</small></span></div>
      </div>

      {enabled && (
        <section className="overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Apple media discovery">
          <div className="flex items-start gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
            <span className={`mt-1 size-2 shrink-0 rounded-full ${state?.status === "ready" ? "bg-emerald-500" : state?.status === "error" ? "bg-red-500" : "bg-amber-500"}`} />
            <div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold capitalize">{state?.status.replaceAll("_", " ") ?? "Connecting"}</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{state?.detail ?? "Starting the private local controller…"}</p></div>
            {controller.isFetching && <LoaderCircle className="size-4 animate-spin text-[var(--text-muted)]" />}
          </div>
          <div className="grid gap-3 p-3">
            {state?.devices.map((device) => <AppleTvDeviceCard device={device} key={device.identifier} />)}
            {state && state.devices.length === 0 && <p className="m-0 px-3 py-6 text-center text-[10px] text-[var(--text-muted)]">Apple TV and HomePod devices will appear automatically on this network.</p>}
          </div>
        </section>
      )}

      <aside className="flex gap-3 rounded-xl bg-[var(--accent-soft)] p-4 text-[10px] leading-relaxed text-[var(--text-muted)]"><HardDrive className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><p className="m-0"><b className="text-[var(--text)]">About HomePod climate readings</b><br />Apple exposes HomePod temperature and humidity only through its HomeKit fabric. Apple TV media pairing cannot read those sensors; Haven can ingest them once Apple supports controller-key sharing or the HomePod is paired directly to Haven.</p></aside>

      <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <summary className="cursor-pointer text-[10px] font-semibold">Helper, private storage, and discovery timing</summary>
        <div className="mt-4 grid gap-3">
          <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Python command<input aria-label="Apple TV Python command" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" onChange={(event) => setPythonCommand(event.target.value)} value={pythonCommand} /></label>
          <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Helper script<input aria-label="Apple TV helper script" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" onChange={(event) => setHelperScript(event.target.value)} value={helperScript} /></label>
          <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Private pairing store<input aria-label="Apple TV pairing store" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-[10px]" onChange={(event) => setStoragePath(event.target.value)} value={storagePath} /></label>
          <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Rescan interval<input aria-label="Apple TV rescan interval" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={86_400} min={10} onChange={(event) => setScanSeconds(event.target.valueAsNumber)} type="number" value={scanSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Search window<input aria-label="Apple TV search window" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={30} min={1} onChange={(event) => setSearchSeconds(event.target.valueAsNumber)} type="number" value={searchSeconds} /></label></div>
        </div>
      </details>

      {update.isSuccess && <p className="m-0 rounded-lg bg-emerald-500/10 px-3 py-2 text-[10px] text-emerald-500">Settings applied. Discovery and pairing stay live without a restart.</p>}
      {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={update.isSuccess ? onSaved : onCancel} type="button">{update.isSuccess ? "Done" : "Cancel"}</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Apply Apple TV setup"}</button></div>
    </form>
  );
}
