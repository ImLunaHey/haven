import { useQueryClient } from "@tanstack/react-query";
import { Cloud, KeyRound, LoaderCircle, LogOut, RadioTower } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { api } from "../api";
import { queryKeys } from "../queries/queryKeys";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, UpdateIntegrationSettingsInput } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function NetatmoIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["netatmo"]; onCancel: () => void; onSaved: () => void }) {
  const queryClient = useQueryClient();
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [clientId, setClientId] = useState(settings.client_id);
  const [clientSecret, setClientSecret] = useState("");
  const [redirectUri, setRedirectUri] = useState(settings.redirect_uri);
  const [scopes, setScopes] = useState(settings.scopes);
  const [webhookUrl, setWebhookUrl] = useState(settings.webhook_url);
  const [webhookSecret, setWebhookSecret] = useState("");
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [eventPollSeconds, setEventPollSeconds] = useState(settings.event_poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [oauthError, setOauthError] = useState<string | null>(null);

  useEffect(() => {
    const connected = async (event: MessageEvent) => {
      if (event.origin !== window.location.origin || event.data?.type !== "haven:netatmo-connected") return;
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationSettings }),
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers }),
      ]);
      onSaved();
    };
    window.addEventListener("message", connected);
    return () => window.removeEventListener("message", connected);
  }, [onSaved, queryClient]);

  const valid = clientId.trim().length > 0
    && (settings.client_secret_configured || clientSecret.trim().length > 0)
    && /^https?:\/\//.test(redirectUri.trim()) && scopes.trim().length > 0
    && (!webhookUrl.trim() || /^https:\/\//.test(webhookUrl.trim()))
    && (!webhookUrl.trim() || settings.webhook_secret_configured || webhookSecret.trim().length >= 24)
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && eventPollSeconds >= 15 && eventPollSeconds <= 600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;
  const input = (disconnect = false): UpdateIntegrationSettingsInput => ({
    integration: "netatmo",
    enabled: settings.account_connected ? enabled : false,
    client_id: clientId.trim(),
    client_secret: clientSecret.trim() || null,
    redirect_uri: redirectUri.trim(),
    scopes: scopes.trim(),
    webhook_url: webhookUrl.trim(),
    webhook_secret: webhookSecret.trim() || null,
    poll_seconds: pollSeconds,
    event_poll_seconds: eventPollSeconds,
    timeout_seconds: timeoutSeconds,
    disconnect,
  });
  const save = (event: FormEvent) => { event.preventDefault(); update.mutate(input(), { onSuccess: onSaved }); };
  const connect = () => {
    setOauthError(null);
    const popup = window.open("about:blank", "haven-netatmo-oauth", "popup,width=620,height=760");
    if (!popup) { setOauthError("Allow pop-ups for Haven, then try again."); return; }
    update.mutate(input(), {
      onError: (error) => { popup.close(); setOauthError(error.message); },
      onSuccess: async () => {
        try { popup.location.href = (await api.startNetatmoAuthorization()).authorization_url; }
        catch (error) { popup.close(); setOauthError(error instanceof Error ? error.message : "Could not start Netatmo authorization"); }
      },
    });
  };
  const error = oauthError ?? update.error?.message;

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={save}>
    <label className="flex items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Netatmo Connect account</b><small className="mt-1 block text-[10px] text-[var(--text-muted)]">Energy, Security, Weather, and Aircare through the official API.</small></span><input aria-label="Netatmo Connect account" checked={enabled} disabled={!settings.account_connected} onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /></label>
    <section className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <p className="m-0 flex gap-2 text-[9px] text-[var(--text-muted)]"><KeyRound className="size-3.5 shrink-0 text-[var(--accent)]" />Create a Netatmo Connect application and register the exact callback URL. Request only the scopes needed by products in this home.</p>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client ID<input aria-label="Netatmo OAuth client ID" className={inputClass} onChange={(event) => setClientId(event.target.value)} value={clientId} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client secret<input aria-label="Netatmo OAuth client secret" className={inputClass} onChange={(event) => setClientSecret(event.target.value)} placeholder={settings.client_secret_configured ? "Stored — enter only to replace" : "Required"} type="password" value={clientSecret} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth callback URL<input aria-label="Netatmo OAuth callback URL" className={`${inputClass} font-mono`} onChange={(event) => setRedirectUri(event.target.value)} placeholder={`${window.location.origin}/api/integrations/netatmo/oauth/callback`} value={redirectUri} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth scopes<textarea aria-label="Netatmo OAuth scopes" className={`${inputClass} min-h-20 py-2 font-mono`} onChange={(event) => setScopes(event.target.value)} value={scopes} /></label>
    </section>
    <section className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><p className="m-0 flex gap-2 text-[9px] text-[var(--text-muted)]"><RadioTower className="size-3.5 shrink-0 text-[var(--accent)]" />Polling always recovers state. For push delivery, use a public HTTPS URL ending in Haven&apos;s webhook path and the same 24+ character secret.</p><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Public webhook URL (optional)<input aria-label="Netatmo webhook URL" className={`${inputClass} font-mono`} onChange={(event) => setWebhookUrl(event.target.value)} placeholder="https://haven.example/api/integrations/netatmo/webhook/your-secret" value={webhookUrl} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Webhook path secret (optional)<input aria-label="Netatmo webhook secret" className={inputClass} onChange={(event) => setWebhookSecret(event.target.value)} placeholder={settings.webhook_secret_configured ? "Stored — enter only to replace" : "Use a long random value"} type="password" value={webhookSecret} /></label></section>
    <div className="grid grid-cols-3 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Device refresh seconds<input aria-label="Netatmo device refresh interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Event recovery seconds<input aria-label="Netatmo event refresh interval" className={inputClass} max={600} min={15} onChange={(event) => setEventPollSeconds(event.target.valueAsNumber)} type="number" value={eventPollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Timeout seconds<input aria-label="Netatmo request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div>
    <p className="m-0 text-[9px] text-[var(--text-muted)]">Haven exposes only state and controls returned by the granted account. Camera snapshots stay behind the authenticated backend; browser live video is not advertised.</p>
    {error && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
    <div className="flex flex-wrap justify-between gap-2 border-t border-[var(--separator)] pt-4">{settings.account_connected ? <button className="inline-flex min-h-10 items-center gap-2 text-xs text-[var(--danger)]" onClick={() => update.mutate(input(true), { onSuccess: onSaved })} type="button"><LogOut className="size-3.5" />Disconnect</button> : <span />}<div className="flex gap-2"><button className="min-h-10 px-4 text-xs" onClick={onCancel} type="button">Cancel</button>{!settings.account_connected && <button className="min-h-10 rounded-lg border border-[var(--accent)] px-4 text-xs text-[var(--accent)] disabled:opacity-50" disabled={!valid || update.isPending} onClick={connect} type="button">Connect Netatmo</button>}<button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={!valid || update.isPending} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}Save</button></div></div>
  </form>;
}
