import { Cloud, KeyRound, LoaderCircle, LockKeyhole, PanelsTopLeft, Thermometer } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function SwitchBotIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["switchbot"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [token, setToken] = useState("");
  const [secret, setSecret] = useState("");
  const [removeCredentials, setRemoveCredentials] = useState(false);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const stored = settings.token_configured && settings.secret_configured && !removeCredentials;
  const replacements = token.trim().length > 0 && secret.trim().length > 0;
  const valid = (!enabled || stored || replacements)
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "switchbot",
      enabled,
      token: token.trim() || (removeCredentials ? "" : null),
      secret: secret.trim() || (removeCredentials ? "" : null),
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Connect a SwitchBot account</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Use signed provider requests to discover and control supported account devices.</small></span>
      <input aria-label="Connect a SwitchBot account" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><LockKeyhole className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Locks</b><small className="text-[8px] text-[var(--text-muted)]">Confirmed lock state</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><PanelsTopLeft className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Coverings</b><small className="text-[8px] text-[var(--text-muted)]">Curtain, blind and garage</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Thermometer className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Heating</b><small className="text-[8px] text-[var(--text-muted)]">Radiator temperature and modes</small></span></div>
    </div>

    <section aria-labelledby="switchbot-credentials-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="switchbot-credentials-title">Developer credentials</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Create a token in the SwitchBot app profile under Developer Options. Both values stay in Haven's local configuration.</p></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">API token<input aria-label="SwitchBot API token" autoCapitalize="none" autoComplete="off" className={inputClass} disabled={removeCredentials} onChange={(event) => setToken(event.target.value)} placeholder={settings.token_configured ? "Stored securely — enter only to replace" : "Required API token"} type="password" value={token} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Client secret<input aria-label="SwitchBot client secret" autoCapitalize="none" autoComplete="off" className={inputClass} disabled={removeCredentials} onChange={(event) => setSecret(event.target.value)} placeholder={settings.secret_configured ? "Stored securely — enter only to replace" : "Required client secret"} type="password" value={secret} /></label>
      {(settings.token_configured || settings.secret_configured) && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored SwitchBot credentials" checked={removeCredentials} onChange={(event) => { setRemoveCredentials(event.target.checked); if (event.target.checked) { setToken(""); setSecret(""); } }} type="checkbox" />Remove both stored credentials</label>}
      <p className="m-0 flex items-start gap-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3 shrink-0 text-[var(--accent)]" />Haven signs each request with HMAC-SHA256. This integration requires provider connectivity; local Bluetooth control remains a separate path.</p>
    </section>

    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="SwitchBot update interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="SwitchBot request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(timeoutSeconds) ? timeoutSeconds : ""} /></label>
    </div>

    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save SwitchBot account"}</button></div>
  </form>;
}
