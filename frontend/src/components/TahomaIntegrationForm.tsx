import { DoorClosed, KeyRound, LoaderCircle, PanelsTopLeft, ShieldAlert, Thermometer } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function TahomaIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["tahoma"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [host, setHost] = useState(settings.host);
  const [token, setToken] = useState("");
  const [removeToken, setRemoveToken] = useState(false);
  const [verifyTls, setVerifyTls] = useState(settings.verify_tls);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const stored = settings.token_configured && !removeToken;
  const originValid = /^https:\/\/[^/?#]+(?::\d+)?$/.test(host.trim());
  const valid = (!enabled || (originValid && (stored || token.trim().length > 0)))
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "tahoma",
      enabled,
      host: host.trim().replace(/\/$/, ""),
      token: token.trim() || (removeToken ? "" : null),
      verify_tls: verifyTls,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><DoorClosed className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Connect a TaHoma gateway</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Use official developer mode directly on the local gateway.</small></span>
      <input aria-label="Connect a TaHoma gateway" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><PanelsTopLeft className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Openings</b><small className="text-[8px] text-[var(--text-muted)]">Blinds, curtains, gates and garage</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Thermometer className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Climate</b><small className="text-[8px] text-[var(--text-muted)]">Reported heating controls</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><ShieldAlert className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Security</b><small className="text-[8px] text-[var(--text-muted)]">Locks, alarms and sirens</small></span></div>
    </div>

    <section aria-labelledby="tahoma-connection-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="tahoma-connection-title">Local developer mode</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Generate a developer token in TaHoma, then enter the gateway origin printed from its PIN. The token never reaches a browser after saving.</p></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Gateway HTTPS origin<input aria-label="TaHoma gateway origin" autoCapitalize="none" autoComplete="url" className={inputClass} onChange={(event) => setHost(event.target.value)} placeholder="https://gateway-1234-5678-9012.local:8443" type="url" value={host} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Developer token<input aria-label="TaHoma developer token" autoCapitalize="none" autoComplete="off" className={inputClass} disabled={removeToken} onChange={(event) => setToken(event.target.value)} placeholder={settings.token_configured ? "Stored securely — enter only to replace" : "Required developer token"} type="password" value={token} /></label>
      {settings.token_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored TaHoma token" checked={removeToken} onChange={(event) => { setRemoveToken(event.target.checked); if (event.target.checked) setToken(""); }} type="checkbox" />Remove stored developer token</label>}
      <label className="flex items-start gap-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><input aria-label="Verify TaHoma TLS certificate" checked={verifyTls} className="mt-0.5" onChange={(event) => setVerifyTls(event.target.checked)} type="checkbox" /><span><b className="block text-[var(--text)]">Verify gateway certificate</b>Leave disabled for the gateway's normal self-signed certificate. Enable only after installing a trusted certificate.</span></label>
      <p className="m-0 flex items-start gap-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3 shrink-0 text-[var(--accent)]" />Haven keeps one local event listener active and uses a bounded setup refresh for recovery.</p>
    </section>

    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Recovery refresh in seconds<input aria-label="TaHoma recovery refresh" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="TaHoma request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(timeoutSeconds) ? timeoutSeconds : ""} /></label>
    </div>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save TaHoma gateway"}</button></div>
  </form>;
}
