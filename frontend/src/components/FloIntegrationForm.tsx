import { Cloud, Droplets, Gauge, KeyRound, LoaderCircle, ShieldAlert } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function FloIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["flo"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [username, setUsername] = useState(settings.username);
  const [password, setPassword] = useState("");
  const [removePassword, setRemovePassword] = useState(false);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const stored = settings.password_configured && !removePassword;
  const valid = (!enabled || (username.trim().length > 0 && (stored || password.length > 0)))
    && pollSeconds >= 30 && pollSeconds <= 3_600 && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "flo", enabled, username: username.trim(), password: password || (removePassword ? "" : null), poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Connect a Flo account</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Monitor water safety and control supported shutoff valves.</small></span>
      <input aria-label="Connect a Flo account" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Droplets className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Shutoff</b><small className="text-[8px] text-[var(--text-muted)]">Confirmed open and closed state</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><ShieldAlert className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Leaks</b><small className="text-[8px] text-[var(--text-muted)]">Detector and account alerts</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Gauge className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Water data</b><small className="text-[8px] text-[var(--text-muted)]">Flow, pressure and daily usage</small></span></div>
    </div>
    <section aria-labelledby="flo-credentials-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="flo-credentials-title">Flo account</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Credentials are used by Haven to obtain a short-lived provider token. Neither the password nor token is returned to the interface.</p></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Account email<input aria-label="Flo account email" autoCapitalize="none" autoComplete="username" className={inputClass} onChange={(event) => setUsername(event.target.value)} type="email" value={username} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Password<input aria-label="Flo account password" autoComplete="current-password" className={inputClass} disabled={removePassword} onChange={(event) => setPassword(event.target.value)} placeholder={settings.password_configured ? "Stored securely — enter only to replace" : "Required password"} type="password" value={password} /></label>
      {settings.password_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored Flo password" checked={removePassword} onChange={(event) => { setRemovePassword(event.target.checked); if (event.target.checked) setPassword(""); }} type="checkbox" />Remove stored password</label>}
      <p className="m-0 flex items-start gap-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3 shrink-0 text-[var(--accent)]" />This integration needs internet and Flo service availability. Last confirmed readings are retained but devices become unavailable during an outage.</p>
    </section>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="Flo update interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="Flo request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(timeoutSeconds) ? timeoutSeconds : ""} /></label>
    </div>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Flo account"}</button></div>
  </form>;
}
