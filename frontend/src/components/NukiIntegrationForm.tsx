import { Check, KeyRound, LoaderCircle, Plus, RadioTower, Search, Trash2, Webhook } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import { useAuthorizeNukiBridge } from "../queries/useAuthorizeNukiBridge";
import { useNukiBridgeDiscoveryQuery } from "../queries/useNukiBridgeDiscoveryQuery";
import type { IntegrationSettings } from "../types";

type Settings = IntegrationSettings["nuki"];
type BridgeDraft = Settings["bridges"][number] & {
  token: string;
  callback_secret: string;
  draftKey: string;
};

let nextDraftKey = 0;
const draftKey = () => `nuki-draft-${++nextDraftKey}`;
const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function NukiIntegrationForm({ settings, onCancel, onSaved }: {
  settings: Settings;
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const authorization = useAuthorizeNukiBridge();
  const discovery = useNukiBridgeDiscoveryQuery();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [bridges, setBridges] = useState<BridgeDraft[]>(() => settings.bridges.map((bridge) => ({
    ...bridge,
    token: "",
    callback_secret: "",
    draftKey: draftKey(),
  })));

  const change = <K extends keyof BridgeDraft>(index: number, key: K, value: BridgeDraft[K]) => {
    setBridges((current) => current.map((bridge, item) => item === index ? { ...bridge, [key]: value } : bridge));
  };
  const add = () => setBridges((current) => {
    const number = current.length + 1;
    return [...current, {
      id: `nuki-${number}`,
      name: `Nuki bridge ${number}`,
      host: "http://",
      token: "",
      token_configured: false,
      callback_url: "",
      callback_secret: "",
      callback_secret_configured: false,
      draftKey: draftKey(),
    }];
  });
  const addCandidate = (candidate: { id: string; name: string; host: string }) => {
    setBridges((current) => current.some((bridge) => bridge.host === candidate.host) ? current : [...current, {
      ...candidate,
      token: "",
      token_configured: false,
      callback_url: "",
      callback_secret: "",
      callback_secret_configured: false,
      draftKey: draftKey(),
    }]);
  };
  const authorize = (index: number) => {
    const bridge = bridges[index];
    authorization.mutate({ host: bridge.host.trim() }, {
      onSuccess: ({ token }) => setBridges((current) => current.map((candidate, item) => item === index ? { ...candidate, token, token_configured: true } : candidate)),
    });
  };
  const complete = bridges.every((bridge) => {
    const callbackConfigured = !bridge.callback_url.trim()
      || bridge.callback_secret.length >= 24
      || bridge.callback_secret_configured;
    return bridge.id.trim()
      && bridge.name.trim()
      && /^http:\/\/[^/?#]+(?::\d+)?$/.test(bridge.host.trim())
      && (bridge.token || bridge.token_configured)
      && callbackConfigured;
  });

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "nuki",
      enabled,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
      bridges: bridges.map(({ id, name, host, token, callback_url, callback_secret }) => ({
        id: id.trim(),
        name: name.trim(),
        host: host.trim().replace(/\/$/, ""),
        token: token || null,
        callback_url: callback_url.trim(),
        callback_secret: callback_url.trim() ? callback_secret || null : null,
      })),
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><KeyRound className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct Nuki Bridge access</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Local locks, door sensors and intercom Openers with confirmed controls.</small></span>
      <input aria-label="Direct Nuki Bridge access" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="rounded-xl border border-[var(--separator)] bg-[var(--accent-soft)] p-4 text-[10px] leading-relaxed text-[var(--text-muted)]"><b className="text-[var(--text)]">Access controls are protected.</b> Unlock, unlatch, electric-strike and ring-to-open actions require Haven’s protected-command confirmation and cannot run through ordinary scenes or automations.</div>

    <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">Local bridges</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Enable the HTTP API in the Nuki app, then add each bridge origin and token.</p></div><div className="flex shrink-0 gap-2"><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={discovery.isFetching} onClick={() => void discovery.refetch()} type="button">{discovery.isFetching ? <LoaderCircle className="size-3.5 animate-spin" /> : <Search className="size-3.5" />}Find bridges</button><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold" onClick={add} type="button"><Plus className="size-3.5" />Add bridge</button></div></div>
    {discovery.data && <div className="grid gap-2 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Official discovery returns bridges recently published for this internet connection. Runtime control remains local; manual setup is always available.</p>{discovery.data.length === 0 ? <p className="m-0 text-[10px] font-semibold">No published bridges found.</p> : discovery.data.map((candidate) => <button aria-label={`Add ${candidate.name}`} className="flex min-h-10 items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-left" key={`${candidate.id}:${candidate.host}`} onClick={() => addCandidate(candidate)} type="button"><RadioTower className="size-3.5 text-[var(--accent)]" /><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{candidate.name}</b><small className="block truncate text-[8px] text-[var(--text-muted)]">{candidate.host}</small></span><Plus className="size-3.5" /></button>)}</div>}
    {discovery.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{discovery.error.message}</p>}
    {bridges.length === 0 && <button className="grid min-h-24 place-items-center rounded-xl border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] text-xs" onClick={add} type="button">Add your first Nuki Bridge</button>}

    <div className="grid gap-3">{bridges.map((bridge, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={bridge.draftKey}>
      <legend className="sr-only">Nuki Bridge {index + 1}</legend>
      <div className="flex items-center gap-3"><RadioTower className="size-4 text-[var(--accent)]" /><b className="min-w-0 flex-1 truncate text-[11px]">{bridge.name || `Bridge ${index + 1}`}</b><button aria-label={`Remove ${bridge.name || `Nuki Bridge ${index + 1}`}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setBridges((current) => current.filter((_, item) => item !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`Nuki Bridge ${index + 1} name`} className={inputClass} onChange={(event) => change(index, "name", event.target.value)} value={bridge.name} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable setup ID<input aria-label={`Nuki Bridge ${index + 1} ID`} className={inputClass} onChange={(event) => change(index, "id", event.target.value)} value={bridge.id} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Bridge origin<input aria-label={`Nuki Bridge ${index + 1} origin`} autoCapitalize="none" className={inputClass} onChange={(event) => change(index, "host", event.target.value)} placeholder="http://192.168.1.50:8080" type="url" value={bridge.host} /></label>
      <div className="grid gap-2"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Bridge API token {bridge.token_configured && <span className="font-normal text-[var(--success)]">Stored—leave blank to keep it</span>}<input aria-label={`Nuki Bridge ${index + 1} token`} autoComplete="new-password" className={inputClass} onChange={(event) => change(index, "token", event.target.value)} placeholder={bridge.token_configured ? "••••••••" : "Required"} type="password" value={bridge.token} /></label><div className="flex items-center justify-between gap-3"><p className="m-0 text-[8px] leading-relaxed text-[var(--text-muted)]">Or enable button authorization in the Nuki app, start authorization, then press the Bridge button within 30 seconds.</p><button className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={authorization.isPending || !/^http:\/\/[^/?#]+(?::\d+)?$/.test(bridge.host.trim())} onClick={() => authorize(index)} type="button">{authorization.isPending ? <LoaderCircle className="size-3 animate-spin" /> : bridge.token_configured ? <Check className="size-3 text-[var(--success)]" /> : <KeyRound className="size-3" />}{bridge.token_configured ? "Authorized" : "Authorize"}</button></div></div>
      <details className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3"><summary className="flex cursor-pointer items-center gap-2 text-[10px] font-semibold"><Webhook className="size-3.5 text-[var(--accent)]" />Immediate state callbacks</summary><div className="mt-3 grid gap-3"><p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Optional. Use an HTTP URL reachable by this bridge. It must end in <code>/api/integrations/nuki/callback/{bridge.id || "bridge-id"}/your-secret</code>. Haven keeps polling as recovery.</p><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Callback URL<input aria-label={`Nuki Bridge ${index + 1} callback URL`} autoCapitalize="none" className={inputClass} onChange={(event) => change(index, "callback_url", event.target.value)} placeholder={`http://haven.local:8080/api/integrations/nuki/callback/${bridge.id || "bridge-id"}/…`} type="url" value={bridge.callback_url} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Callback secret {bridge.callback_secret_configured && <span className="font-normal text-[var(--success)]">Stored—leave blank to keep it</span>}<input aria-label={`Nuki Bridge ${index + 1} callback secret`} autoComplete="new-password" className={inputClass} minLength={24} onChange={(event) => change(index, "callback_secret", event.target.value)} placeholder={bridge.callback_secret_configured ? "••••••••" : "At least 24 characters"} type="password" value={bridge.callback_secret} /></label></div></details>
    </fieldset>)}</div>
    {authorization.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{authorization.error.message}</p>}

    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Connection limits</summary><div className="mt-4 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Polling recovery interval<input aria-label="Nuki polling interval" className={inputClass} min={10} max={3600} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="Nuki request timeout" className={inputClass} min={1} max={60} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && bridges.length === 0) || (bridges.length > 0 && !complete)} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Nuki setup"}</button></div>
  </form>;
}
