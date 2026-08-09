import { BellRing, ExternalLink, LoaderCircle, Save, Trash2 } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { useNotificationDeliverySettingsQuery } from "../queries/useNotificationDeliverySettingsQuery";
import { useTestNotificationDelivery } from "../queries/useTestNotificationDelivery";
import { useUpdateNotificationDeliverySettings } from "../queries/useUpdateNotificationDeliverySettings";

export default function NotificationDeliverySettings() {
  const settings = useNotificationDeliverySettingsQuery();
  const update = useUpdateNotificationDeliverySettings();
  const testDelivery = useTestNotificationDelivery();
  const [enabled, setEnabled] = useState(false);
  const [webhookKey, setWebhookKey] = useState("");
  const [title, setTitle] = useState("Haven");
  const [sound, setSound] = useState("default");
  const [interruption, setInterruption] = useState("active");
  const [quietInterruption, setQuietInterruption] = useState("passive");
  const [volume, setVolume] = useState(1);
  const [attempts, setAttempts] = useState(3);
  const [retrySeconds, setRetrySeconds] = useState(2);
  const [expirationMinutes, setExpirationMinutes] = useState(15);
  const current = settings.data;

  useEffect(() => {
    if (!current) return;
    setEnabled(current.enabled);
    setTitle(current.title);
    setSound(current.sound);
    setInterruption(current.interruption_level);
    setQuietInterruption(current.quiet_hours_interruption_level);
    setVolume(current.critical_volume);
    setAttempts(current.max_attempts);
    setRetrySeconds(current.retry_seconds);
    setExpirationMinutes(current.expiration_minutes);
  }, [current]);

  const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";
  const input = (clearWebhook = false) => ({
    enabled: clearWebhook ? false : enabled,
    webhook_key: webhookKey.trim() || null,
    clear_webhook: clearWebhook,
    title: title.trim(),
    sound: sound.trim(),
    interruption_level: interruption,
    quiet_hours_interruption_level: quietInterruption,
    critical_volume: volume,
    max_attempts: attempts,
    retry_seconds: retrySeconds,
    expiration_minutes: expirationMinutes,
  });
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate(input(), { onSuccess: () => setWebhookKey("") });
  };
  const configured = Boolean(current?.enabled && current.webhook_configured);

  return <section className="panel settings-section">
    <div className="mb-4 flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><BellRing className="size-4" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-[13px] font-semibold">Notification delivery</h2><p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Alerts stay in Haven first. brrr can deliver them privately to Apple devices.</p></div><span className={`rounded-full px-2.5 py-1 text-[9px] ${configured ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{configured ? "Connected" : "Local only"}</span></div>
    {settings.isPending ? <p className="m-0 flex min-h-20 items-center justify-center gap-2 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Loading delivery settings…</p> : current && <form className="grid gap-3" onSubmit={submit}>
      <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="min-w-0 flex-1"><b className="block text-[10px]">Deliver through brrr</b><small className="text-[9px] text-[var(--text-muted)]">Changes save to the local config and hot-reload.</small></span><input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Webhook key<input className={inputClass} type="password" autoComplete="new-password" value={webhookKey} onChange={(event) => setWebhookKey(event.target.value)} placeholder={current.webhook_configured ? "Configured — leave blank to keep" : "br_… from the brrr app"} /></label>
      <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Notification title<input className={inputClass} value={title} onChange={(event) => setTitle(event.target.value)} /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Sound<input className={inputClass} value={sound} onChange={(event) => setSound(event.target.value)} /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Routine priority<select className={inputClass} value={interruption} onChange={(event) => setInterruption(event.target.value)}><option value="passive">Passive</option><option value="active">Active</option><option value="time-sensitive">Time sensitive</option><option value="critical">Critical</option></select></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Quiet-hours priority<select className={inputClass} value={quietInterruption} onChange={(event) => setQuietInterruption(event.target.value)}><option value="passive">Passive</option><option value="active">Active</option><option value="time-sensitive">Time sensitive</option><option value="critical">Critical</option></select></label></div>
      <details className="rounded-lg border border-[var(--separator)] p-3"><summary className="cursor-pointer text-[10px] font-semibold">Delivery reliability</summary><div className="mt-3 grid grid-cols-2 gap-2"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Critical volume<input className={inputClass} type="number" min="0" max="1" step="0.1" value={volume} onChange={(event) => setVolume(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Attempts<input className={inputClass} type="number" min="1" max="5" value={attempts} onChange={(event) => setAttempts(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Retry delay (seconds)<input className={inputClass} type="number" min="1" max="60" value={retrySeconds} onChange={(event) => setRetrySeconds(event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Expires after (minutes)<input className={inputClass} type="number" min="1" max="1440" value={expirationMinutes} onChange={(event) => setExpirationMinutes(event.target.valueAsNumber)} /></label></div></details>
      <div className="flex flex-wrap gap-2"><button className="inline-flex min-h-10 flex-1 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={update.isPending || !current.config_writable || (enabled && !current.webhook_configured && !webhookKey.trim())} type="submit"><Save className="size-3.5" />{update.isPending ? "Saving…" : "Save delivery"}</button><button className="min-h-10 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={!configured || testDelivery.isPending} onClick={() => testDelivery.mutate()} type="button">{testDelivery.isPending ? "Sending…" : testDelivery.isSuccess ? "Test sent" : "Send test"}</button>{current.webhook_configured && <button aria-label="Remove brrr webhook" className="grid size-10 place-items-center rounded-lg border border-[var(--separator)] text-[var(--danger)] disabled:opacity-50" disabled={update.isPending} onClick={() => update.mutate(input(true), { onSuccess: () => setWebhookKey("") })} type="button"><Trash2 className="size-3.5" /></button>}<a aria-label="Open brrr setup guide" className="grid size-10 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)]" href="https://brrr.now/docs/" rel="noreferrer" target="_blank"><ExternalLink className="size-3.5" /></a></div>
      {(settings.isError || update.isError || testDelivery.isError) && <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">{update.error?.message ?? (testDelivery.isError ? "The test could not be delivered; the internal alert is still safe." : "Notification settings are temporarily unavailable.")}</p>}
    </form>}
  </section>;
}
