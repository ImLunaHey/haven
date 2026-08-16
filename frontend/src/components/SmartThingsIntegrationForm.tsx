import { Cloud, KeyRound, LoaderCircle, RadioTower } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function SmartThingsIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["smartthings"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [accessToken, setAccessToken] = useState("");
  const [clearAccessToken, setClearAccessToken] = useState(false);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const hasCredential = settings.access_token_configured && !clearAccessToken;
  const valid = (!enabled || hasCredential || accessToken.trim().length > 0)
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "smartthings",
      enabled,
      access_token: accessToken.trim() || (clearAccessToken ? "" : null),
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Connect a SmartThings account</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Discover account devices and publish confirmed provider state through Haven.</small></span>
      <input aria-label="Connect a SmartThings account" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Cloud className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Official API</b><small className="text-[8px] text-[var(--text-muted)]">Versioned REST access</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><RadioTower className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Confirmed state</b><small className="text-[8px] text-[var(--text-muted)]">Bounded polling and health</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Secret-safe</b><small className="text-[8px] text-[var(--text-muted)]">Token is never returned</small></span></div>
    </div>

    <section aria-labelledby="smartthings-token-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="smartthings-token-title">Account access</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Use an OAuth access token issued for your SmartThings account with device and location read access plus device command access. Haven stores it only in the local configuration.</p></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Access token<input aria-label="SmartThings access token" autoCapitalize="none" autoComplete="off" className={inputClass} disabled={clearAccessToken} onChange={(event) => setAccessToken(event.target.value)} placeholder={settings.access_token_configured ? "Stored securely — enter only to replace" : "Required OAuth access token"} type="password" value={accessToken} /></label>
      {settings.access_token_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored SmartThings token" checked={clearAccessToken} onChange={(event) => { setClearAccessToken(event.target.checked); if (event.target.checked) setAccessToken(""); }} type="checkbox" />Remove the stored account token</label>}
    </section>

    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="SmartThings update interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="SmartThings request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(timeoutSeconds) ? timeoutSeconds : ""} /></label>
    </div>

    <p className="m-0 rounded-lg bg-[var(--surface-muted)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]">Switches, lights, locks, shades, climate controls, sensors, batteries, power, and energy are exposed only when the device reports those capabilities. Account location and room names are used to suggest placement during setup; Haven never moves an added device automatically.</p>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save SmartThings account"}</button></div>
  </form>;
}
