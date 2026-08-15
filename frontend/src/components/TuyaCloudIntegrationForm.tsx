import { Cloud, KeyRound, LoaderCircle, RadioTower } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";
const regions = [
  ["central_europe", "Central Europe"],
  ["western_europe", "Western Europe"],
  ["western_america", "Western America"],
  ["eastern_america", "Eastern America"],
  ["china", "China"],
  ["india", "India"],
] as const;

export default function TuyaCloudIntegrationForm({ id, name, settings, onCancel, onSaved }: {
  id: "tuya" | "smart_life";
  name: string;
  settings: IntegrationSettings["tuya"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [region, setRegion] = useState(settings.region);
  const [accessId, setAccessId] = useState(settings.access_id);
  const [accessSecret, setAccessSecret] = useState("");
  const [clearAccessSecret, setClearAccessSecret] = useState(false);
  const [userId, setUserId] = useState(settings.user_id);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const hasSecret = settings.access_secret_configured && !clearAccessSecret;
  const credentialsReady = accessId.trim().length > 0 && userId.trim().length > 0
    && (hasSecret || accessSecret.trim().length > 0);
  const valid = (!enabled || credentialsReady)
    && regions.some(([value]) => value === region)
    && pollSeconds >= 30 && pollSeconds <= 3_600
    && timeoutSeconds >= 1 && timeoutSeconds <= 60;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: id,
      enabled,
      region,
      access_id: accessId.trim(),
      access_secret: accessSecret.trim() || (clearAccessSecret ? "" : null),
      user_id: userId.trim(),
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cloud className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Connect {name}</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Import linked app-account devices through your own cloud project.</small></span>
      <input aria-label={`Connect ${name}`} checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1">
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Cloud className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Official OpenAPI</b><small className="text-[8px] text-[var(--text-muted)]">Signed first-party requests</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><RadioTower className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Regional</b><small className="text-[8px] text-[var(--text-muted)]">Allowlisted data centres</small></span></div>
      <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Secret-safe</b><small className="text-[8px] text-[var(--text-muted)]">Project secret is redacted</small></span></div>
    </div>

    <section aria-labelledby={`${id}-project-title`} className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <div><b className="block text-xs" id={`${id}-project-title`}>Linked cloud project</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Create a Tuya developer cloud project, select the same data centre as the app account, enable device management/control APIs, and link the {name} app account. Haven never uses another product's embedded client identity.</p></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Data centre<select aria-label={`${name} data centre`} className={inputClass} onChange={(event) => setRegion(event.target.value)} value={region}>{regions.map(([value, label]) => <option key={value} value={value}>{label}</option>)}</select></label>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Access ID<input aria-label={`${name} access ID`} autoCapitalize="none" autoComplete="off" className={inputClass} onChange={(event) => setAccessId(event.target.value)} value={accessId} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Linked user ID<input aria-label={`${name} user ID`} autoCapitalize="none" autoComplete="off" className={inputClass} onChange={(event) => setUserId(event.target.value)} value={userId} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Access secret<input aria-label={`${name} access secret`} autoCapitalize="none" autoComplete="off" className={inputClass} disabled={clearAccessSecret} onChange={(event) => setAccessSecret(event.target.value)} placeholder={settings.access_secret_configured ? "Stored securely — enter only to replace" : "Required project secret"} type="password" value={accessSecret} /></label>
      {settings.access_secret_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label={`Remove stored ${name} secret`} checked={clearAccessSecret} onChange={(event) => { setClearAccessSecret(event.target.checked); if (event.target.checked) setAccessSecret(""); }} type="checkbox" />Remove the stored project secret</label>}
    </section>

    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label={`${name} update interval`} className={inputClass} max={3_600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label={`${name} request timeout`} className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(timeoutSeconds) ? timeoutSeconds : ""} /></label></div>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : `Save ${name} account`}</button></div>
  </form>;
}
