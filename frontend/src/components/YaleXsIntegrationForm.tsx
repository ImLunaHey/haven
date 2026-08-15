import { useQueryClient } from "@tanstack/react-query";
import { Cloud, KeyRound, LoaderCircle, LogOut } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { api } from "../api";
import { queryKeys } from "../queries/queryKeys";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, UpdateIntegrationSettingsInput } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

interface Props {
  brand: "august" | "yale";
  name: string;
  settings: IntegrationSettings["august"];
  onCancel: () => void;
  onSaved: () => void;
}

export default function YaleXsIntegrationForm({ brand, name, settings, onCancel, onSaved }: Props) {
  const queryClient = useQueryClient();
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [clientId, setClientId] = useState(settings.client_id);
  const [clientSecret, setClientSecret] = useState("");
  const [redirectUri, setRedirectUri] = useState(settings.redirect_uri);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [oauthError, setOauthError] = useState<string | null>(null);

  useEffect(() => {
    const connected = async (event: MessageEvent) => {
      if (event.origin !== window.location.origin || event.data?.type !== "haven:yalexs-connected" || event.data?.brand !== brand) return;
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationSettings }),
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers }),
      ]);
      onSaved();
    };
    window.addEventListener("message", connected);
    return () => window.removeEventListener("message", connected);
  }, [brand, onSaved, queryClient]);

  const valid = clientId.trim().length > 0
    && (settings.client_secret_configured || clientSecret.trim().length > 0)
    && /^https?:\/\//.test(redirectUri.trim())
    && pollSeconds >= 15 && pollSeconds <= 3_600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;
  const input = (disconnect = false): UpdateIntegrationSettingsInput => ({
    integration: brand,
    enabled: settings.account_connected ? enabled : false,
    client_id: clientId.trim(),
    client_secret: clientSecret.trim() || null,
    redirect_uri: redirectUri.trim(),
    poll_seconds: pollSeconds,
    timeout_seconds: timeoutSeconds,
    disconnect,
  });
  const save = (event: FormEvent) => {
    event.preventDefault();
    update.mutate(input(), { onSuccess: onSaved });
  };
  const connect = () => {
    setOauthError(null);
    const popup = window.open("about:blank", `haven-${brand}-oauth`, "popup,width=620,height=760");
    if (!popup) {
      setOauthError("Allow pop-ups for Haven, then try again.");
      return;
    }
    update.mutate(input(), {
      onError: (error) => { popup.close(); setOauthError(error.message); },
      onSuccess: async () => {
        try {
          popup.location.href = (await api.startYaleXsAuthorization(brand)).authorization_url;
        } catch (error) {
          popup.close();
          setOauthError(error instanceof Error ? error.message : "Could not start authorization");
        }
      },
    });
  };
  const error = oauthError ?? update.error?.message;

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={save}>
    <label className="flex items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">{name} account</b><small className="mt-1 block text-[10px] text-[var(--text-muted)]">Official OAuth access to homes, locks, keypads and doorbells.</small></span>
      <input aria-label={`${name} account`} checked={enabled} disabled={!settings.account_connected} onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
    </label>
    <section className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <p className="m-0 flex gap-2 text-[9px] text-[var(--text-muted)]"><KeyRound className="size-3.5 shrink-0 text-[var(--accent)]" />Create an OAuth application with {name} and register the exact callback URL. Tokens and client secrets stay in local configuration.</p>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client ID<input aria-label={`${name} OAuth client ID`} className={inputClass} onChange={(event) => setClientId(event.target.value)} value={clientId} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth client secret<input aria-label={`${name} OAuth client secret`} className={inputClass} onChange={(event) => setClientSecret(event.target.value)} placeholder={settings.client_secret_configured ? "Stored — enter only to replace" : "Required"} type="password" value={clientSecret} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">OAuth callback URL<input aria-label={`${name} OAuth callback URL`} className={`${inputClass} font-mono`} onChange={(event) => setRedirectUri(event.target.value)} placeholder={`${window.location.origin}/api/integrations/${brand}/oauth/callback`} value={redirectUri} /></label>
    </section>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Refresh seconds<input aria-label={`${name} refresh interval`} className={inputClass} max={3_600} min={15} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Timeout seconds<input aria-label={`${name} request timeout`} className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label>
    </div>
    <p className="m-0 text-[9px] text-[var(--text-muted)]">Shared or permission-limited locks remain read-only. Commands are confirmed by provider polling. Doorbell images stay behind Haven&apos;s authenticated proxy; live video and talkback are not advertised.</p>
    {error && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
    <div className="flex flex-wrap justify-between gap-2 border-t border-[var(--separator)] pt-4">
      {settings.account_connected ? <button className="inline-flex min-h-10 items-center gap-2 text-xs text-[var(--danger)]" onClick={() => update.mutate(input(true), { onSuccess: onSaved })} type="button"><LogOut className="size-3.5" />Disconnect</button> : <span />}
      <div className="flex gap-2"><button className="min-h-10 px-4 text-xs" onClick={onCancel} type="button">Cancel</button>{!settings.account_connected && <button className="min-h-10 rounded-lg border border-[var(--accent)] px-4 text-xs text-[var(--accent)] disabled:opacity-50" disabled={!valid || update.isPending} onClick={connect} type="button">Connect {name}</button>}<button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={!valid || update.isPending} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}Save</button></div>
    </div>
  </form>;
}
