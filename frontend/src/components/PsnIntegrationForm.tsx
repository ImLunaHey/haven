import { Cloud, Gamepad2, KeyRound, LoaderCircle, Trophy } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function PsnIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["psn"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [npsso, setNpsso] = useState("");
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const credentialReady = settings.npsso_configured || npsso.trim().length >= 16;
  const valid = (!enabled || credentialReady)
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && timeoutSeconds >= 5 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "psn",
      enabled,
      npsso: npsso.trim() || null,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Gamepad2 className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">PlayStation Network activity</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover each registered console by its stable identity, plus separate read-only account activity for online state, current game, Plus status, and trophies.</small></span>
      <input aria-label="PlayStation Network activity" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Cloud className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Cloud presence</b><small className="text-[8px] text-[var(--text-muted)]">Online and current game</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Trophy className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Trophies</b><small className="text-[8px] text-[var(--text-muted)]">Recorded as read-only state</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Private credential</b><small className="text-[8px] text-[var(--text-muted)]">Never returned by the API</small></span></div>
    </div>

    <section aria-labelledby="psn-credential-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="psn-credential-title">Connect your account</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">PlayStation does not publish these read-only account endpoints for third-party automation. Haven spaces requests, backs off when asked, never changes your account, and does not guess which physical console produced account-wide PS5 activity.</p></div>
      <ol className="m-0 grid gap-2 pl-4 text-[9px] leading-relaxed text-[var(--text-muted)]">
        <li><a className="font-semibold text-[var(--accent)]" href="https://www.playstation.com/" rel="noreferrer" target="_blank">Sign in to PlayStation</a> in your browser.</li>
        <li>In the same browser, open the <a className="font-semibold text-[var(--accent)]" href="https://ca.account.sony.com/api/v1/ssocookie" rel="noreferrer" target="_blank">NPSSO credential page</a>.</li>
        <li>Paste either the NPSSO value or the complete JSON response below.</li>
      </ol>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">NPSSO credential
        <input aria-label="PSN NPSSO credential" autoComplete="off" className={inputClass} onChange={(event) => setNpsso(event.target.value)} placeholder={settings.npsso_configured ? "Stored securely — enter only to replace" : "Paste NPSSO or JSON response"} type="password" value={npsso} />
      </label>
      {settings.npsso_configured && <p className="m-0 text-[9px] text-[var(--success)]">A credential is stored. Leave this field empty to keep it.</p>}
    </section>

    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <summary className="cursor-pointer text-[10px] font-semibold">Polling and request timing</summary>
      <div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1">
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Presence interval<input aria-label="PSN presence interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label>
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="PSN request timeout" className={inputClass} max={60} min={5} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label>
      </div>
      <p className="m-0 mt-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Presence follows this interval. Profile, registered-console, and trophy data refresh every 15 minutes to reduce account traffic.</p>
    </details>

    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save PlayStation setup"}</button></div>
  </form>;
}
