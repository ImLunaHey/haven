import { useQueryClient } from "@tanstack/react-query";
import { Cloud, KeyRound, LoaderCircle, LogOut, RadioTower } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { api } from "../api";
import { queryKeys } from "../queries/queryKeys";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, UpdateIntegrationSettingsInput } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function NestIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["nest"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const queryClient = useQueryClient();
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [projectId, setProjectId] = useState(settings.project_id);
  const [clientId, setClientId] = useState(settings.client_id);
  const [clientSecret, setClientSecret] = useState("");
  const [redirectUri, setRedirectUri] = useState(settings.redirect_uri);
  const [subscriptionName, setSubscriptionName] = useState(settings.subscription_name);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [eventPollSeconds, setEventPollSeconds] = useState(settings.event_poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [oauthError, setOauthError] = useState<string | null>(null);
  const credentialReady = projectId.trim().length > 0 && clientId.trim().length > 0
    && (settings.client_secret_configured || clientSecret.trim().length > 0)
    && /^https?:\/\//.test(redirectUri.trim());
  const intervalsValid = pollSeconds >= 30 && pollSeconds <= 3_600
    && eventPollSeconds >= 5 && eventPollSeconds <= 300
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  useEffect(() => {
    const connected = async (event: MessageEvent) => {
      if (event.origin !== window.location.origin || event.data?.type !== "haven:nest-connected") return;
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationSettings }),
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers }),
      ]);
      onSaved();
    };
    window.addEventListener("message", connected);
    return () => window.removeEventListener("message", connected);
  }, [onSaved, queryClient]);

  const input = (disconnect = false): UpdateIntegrationSettingsInput => ({
    integration: "nest",
    enabled: settings.account_connected ? enabled : false,
    project_id: projectId.trim(),
    client_id: clientId.trim(),
    client_secret: clientSecret.trim() || null,
    redirect_uri: redirectUri.trim(),
    subscription_name: subscriptionName.trim(),
    poll_seconds: pollSeconds,
    event_poll_seconds: eventPollSeconds,
    timeout_seconds: timeoutSeconds,
    disconnect,
  });

  const save = (event: FormEvent) => {
    event.preventDefault();
    update.mutate(input(), { onSuccess: onSaved });
  };
  const connect = () => {
    setOauthError(null);
    const popup = window.open("about:blank", "haven-nest-oauth", "popup,width=620,height=760");
    if (!popup) {
      setOauthError("Allow pop-ups for Haven, then try again.");
      return;
    }
    popup.document.title = "Preparing Google Nest…";
    update.mutate(input(), {
      onError: (error) => { popup.close(); setOauthError(error.message); },
      onSuccess: async () => {
        try {
          const result = await api.startNestAuthorization();
          popup.location.href = result.authorization_url;
        } catch (error) {
          popup.close();
          setOauthError(error instanceof Error ? error.message : "Could not start Google authorization");
        }
      },
    });
  };
  const disconnect = () => update.mutate(input(true), { onSuccess: onSaved });
  const error = oauthError ?? update.error?.message;

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={save}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Google Nest Device Access</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Thermostats, cameras and doorbells through Google&apos;s official Smart Device Management API.</small></span>
      <input aria-label="Google Nest Device Access" checked={enabled} className="peer sr-only" disabled={!settings.account_connected} onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] peer-disabled:opacity-50 after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <section aria-labelledby="nest-project-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id="nest-project-title">Device Access project</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Create a Device Access project and a Google OAuth web client. Register the exact callback URL shown below. Secrets and tokens stay in Haven&apos;s local configuration.</p></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Device Access project ID<input aria-label="Nest Device Access project ID" autoCapitalize="none" className={inputClass} onChange={(event) => setProjectId(event.target.value)} value={projectId} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client ID<input aria-label="Nest OAuth client ID" autoCapitalize="none" className={inputClass} onChange={(event) => setClientId(event.target.value)} value={clientId} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client secret<input aria-label="Nest OAuth client secret" autoComplete="off" className={inputClass} onChange={(event) => setClientSecret(event.target.value)} placeholder={settings.client_secret_configured ? "Stored securely — enter only to replace" : "Required"} type="password" value={clientSecret} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth callback URL<input aria-label="Nest OAuth callback URL" autoCapitalize="none" className={`${inputClass} font-mono`} onChange={(event) => setRedirectUri(event.target.value)} placeholder={`${window.location.origin}/api/integrations/nest/oauth/callback`} value={redirectUri} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Pub/Sub subscription name <span>(optional)</span><input aria-label="Nest Pub/Sub subscription name" autoCapitalize="none" className={`${inputClass} font-mono`} onChange={(event) => setSubscriptionName(event.target.value)} placeholder="projects/cloud-project/subscriptions/nest-events" value={subscriptionName} /></label>
    </section>

    <div className="grid grid-cols-3 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Device refresh seconds<input aria-label="Nest device refresh interval" className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Event pull seconds<input aria-label="Nest event pull interval" className={inputClass} max={300} min={5} onChange={(event) => setEventPollSeconds(event.target.valueAsNumber)} type="number" value={eventPollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout seconds<input aria-label="Nest request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div>

    <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--accent-soft)] p-3"><RadioTower className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Confirmed state</b><small className="text-[8px] text-[var(--text-muted)]">Polling plus optional Pub/Sub</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--accent-soft)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Backend-only media</b><small className="text-[8px] text-[var(--text-muted)]">Event image tokens never reach browsers</small></span></div></div>
    <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Live video is not presented until Haven has a native browser-compatible negotiation path; the API&apos;s RTSP credentials are never exposed as a fake browser stream. Camera event images require Pub/Sub.</p>
    {error && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--separator)] pt-4">{settings.account_connected ? <button className="inline-flex min-h-10 items-center gap-2 rounded-lg border border-[var(--danger)] px-4 text-xs text-[var(--danger)] disabled:opacity-50" disabled={update.isPending} onClick={disconnect} type="button"><LogOut className="size-3.5" />Disconnect account</button> : <span />}<div className="flex flex-wrap justify-end gap-2"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button>{!settings.account_connected && <button className="min-h-10 rounded-lg border border-[var(--accent)] px-4 text-xs font-medium text-[var(--accent)] disabled:opacity-50" disabled={update.isPending || !credentialReady || !intervalsValid} onClick={connect} type="button">Connect with Google</button>}<button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !credentialReady || !intervalsValid || (!settings.account_connected && enabled)} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}Save Nest setup</button></div></div>
  </form>;
}
