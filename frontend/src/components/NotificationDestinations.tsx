import { BellRing, Check, LoaderCircle, Pencil, Plus, Send, Trash2, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import {
  useDeleteNotificationDestination,
  useNotificationDestinationsQuery,
  useTestNotificationDestination,
  useUpsertNotificationDestination,
} from "../queries/useNotificationDestinations";
import type {
  NotificationDestination,
  NotificationDestinationKind,
  NotificationFeature,
  UpsertNotificationDestinationInput,
} from "../types";

type EditableKind = Extract<NotificationDestinationKind, "brrr" | "discord" | "ntfy" | "telegram_bot" | "pushover">;

const providerLabels: Record<NotificationDestinationKind, string> = {
  brrr: "brrr",
  discord: "Discord",
  slack: "Slack",
  telegram_bot: "Telegram",
  pushover: "Pushover",
  pushbullet: "Pushbullet",
  ntfy: "ntfy",
  apprise: "Apprise",
  mailgun: "Mailgun",
  sendgrid: "SendGrid",
  twilio_sms: "Twilio SMS",
  clicksend_sms: "ClickSend SMS",
  simplepush: "Simplepush",
  pushsafer: "Pushsafer",
  signal_messenger: "Signal",
  matrix: "Matrix",
  mastodon: "Mastodon",
  prowl: "Prowl",
  join: "Join",
};

const featureLabels: Record<NotificationFeature, string> = {
  title: "Title",
  priority: "Priority",
  sound: "Sound",
  expiry: "Expiry",
  reliable_delivery: "Retry",
};

const editableKinds: { kind: EditableKind; description: string }[] = [
  { kind: "discord", description: "Send alerts to a Discord channel using its incoming webhook." },
  { kind: "ntfy", description: "Publish to an ntfy topic, including a self-hosted server." },
  { kind: "telegram_bot", description: "Send messages through a Telegram bot to one chat." },
  { kind: "pushover", description: "Deliver titled push notifications through Pushover." },
];

const brrrDescription = "Deliver native rich alerts to Apple devices through a brrr webhook key.";

export default function NotificationDestinations() {
  const settings = useNotificationDestinationsQuery();
  const remove = useDeleteNotificationDestination();
  const test = useTestNotificationDestination();
  const [editing, setEditing] = useState<NotificationDestination | "new" | null>(null);
  const current = settings.data;
  const error = settings.error ?? remove.error ?? test.error;

  const removeDestination = (destination: NotificationDestination) => {
    if (window.confirm(`${destination.kind === "brrr" ? "Disconnect" : "Remove"} ${destination.id}? Alerts will stop using this destination.`)) {
      remove.mutate(destination.id, {
        onSuccess: () => setEditing((value) => value !== "new" && value?.id === destination.id ? null : value),
      });
    }
  };

  return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
    <div className="mb-4 flex items-start gap-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><BellRing className="size-4" /></span>
      <div className="min-w-0 flex-1"><h2 className="m-0 text-[13px] font-semibold">Notification destinations</h2><p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Every alert stays in Haven. Add external destinations for the people and channels that should receive it.</p></div>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={!current?.config_writable} onClick={() => setEditing("new")} type="button"><Plus className="size-3.5" />Add</button>
    </div>

    {settings.isPending ? <p className="m-0 flex min-h-20 items-center justify-center gap-2 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Loading destinations…</p> : <div className="grid gap-2">
      {current?.destinations.length ? current.destinations.map((destination) => <DestinationRow
        destination={destination}
        key={destination.id}
        onEdit={() => setEditing(destination)}
        onRemove={() => removeDestination(destination)}
        onTest={() => test.mutate(destination.id)}
        testPending={test.isPending && test.variables === destination.id}
        testSent={test.isSuccess && test.variables === destination.id}
        writable={current.config_writable}
      />) : <p className="m-0 rounded-lg bg-[var(--surface-muted)] p-4 text-center text-[10px] text-[var(--text-muted)]">Alerts are currently local to Haven.</p>}
    </div>}

    {editing && <DestinationForm destination={editing === "new" ? null : editing} onClose={() => setEditing(null)} />}
    {error && <p role="alert" className="mb-0 mt-3 text-[10px] text-[var(--danger)]">{error.message}</p>}
  </section>;
}

function DestinationRow({ destination, onEdit, onRemove, onTest, testPending, testSent, writable }: {
  destination: NotificationDestination;
  onEdit: () => void;
  onRemove: () => void;
  onTest: () => void;
  testPending: boolean;
  testSent: boolean;
  writable: boolean;
}) {
  const status = destination.enabled
    ? destination.configured ? "Active" : "Needs setup"
    : destination.configured ? "Paused" : "Incomplete";
  const detail = destination.topic
    ? `Topic ${destination.topic}`
    : destination.recipient
      ? `Chat ${destination.recipient}`
      : destination.editable ? "Credentials stored privately" : "Managed in haven.toml";
  return <article className="flex flex-wrap items-center gap-3 rounded-lg border border-[var(--separator)] p-3">
    <span className={`size-2 rounded-full ${destination.enabled && destination.configured ? "bg-[var(--success)]" : "bg-[var(--separator-strong)]"}`} />
    <div className="min-w-32 flex-1"><b className="block text-[10px]">{destination.id}</b><span className="text-[9px] text-[var(--text-muted)]">{providerLabels[destination.kind]} · {detail}</span><div className="mt-1 flex flex-wrap gap-1">{destination.features.map((feature) => <span className="rounded bg-[var(--surface-muted)] px-1.5 py-0.5 text-[8px] text-[var(--text-muted)]" key={feature}>{featureLabels[feature]}</span>)}</div></div>
    <span className="rounded-full bg-[var(--surface-muted)] px-2 py-1 text-[9px] text-[var(--text-muted)]">{status}</span>
    <div className="flex gap-1">
      <button aria-label={`Test ${destination.id}`} className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-2.5 text-[9px] font-semibold disabled:opacity-50" disabled={!destination.configured || testPending} onClick={onTest} type="button">{testPending ? <LoaderCircle className="size-3 animate-spin" /> : testSent ? <Check className="size-3" /> : <Send className="size-3" />}{testSent ? "Sent" : "Test"}</button>
      {destination.editable && <button aria-label={`Edit ${destination.id}`} className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] disabled:opacity-50" disabled={!writable} onClick={onEdit} type="button"><Pencil className="size-3" /></button>}
      <button aria-label={`${destination.kind === "brrr" ? "Disconnect" : "Remove"} ${destination.id}`} className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] text-[var(--danger)] disabled:opacity-50" disabled={!writable || (destination.kind === "brrr" && !destination.configured)} onClick={onRemove} type="button"><Trash2 className="size-3" /></button>
    </div>
  </article>;
}

function DestinationForm({ destination, onClose }: { destination: NotificationDestination | null; onClose: () => void }) {
  const save = useUpsertNotificationDestination();
  const [id, setId] = useState(destination?.id ?? "");
  const [kind, setKind] = useState<EditableKind>((destination?.kind as EditableKind | undefined) ?? "discord");
  const [enabled, setEnabled] = useState(destination?.enabled ?? true);
  const [webhookUrl, setWebhookUrl] = useState("");
  const [baseUrl, setBaseUrl] = useState(destination?.base_url ?? "https://ntfy.sh");
  const [topic, setTopic] = useState(destination?.topic ?? "");
  const [recipient, setRecipient] = useState(destination?.recipient ?? "");
  const [token, setToken] = useState("");
  const [secret, setSecret] = useState("");
  const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";
  const configured = destination?.configured ?? false;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const input: UpsertNotificationDestinationInput = {
      enabled,
      kind,
      base_url: kind === "discord" ? webhookUrl.trim() || null : kind === "ntfy" ? baseUrl.trim() || null : null,
      token: kind === "brrr" || kind === "ntfy" || kind === "telegram_bot" || kind === "pushover" ? token.trim() || null : null,
      secret: kind === "pushover" ? secret.trim() || null : null,
      recipient: kind === "telegram_bot" ? recipient.trim() || null : null,
      topic: kind === "ntfy" ? topic.trim() || null : null,
    };
    save.mutate({ id: id.trim(), input }, { onSuccess: onClose });
  };

  return <div className="fixed inset-0 z-50 grid place-items-center bg-black/45 p-4" role="presentation">
    <form aria-label={destination ? `Edit ${destination.id}` : "Add notification destination"} className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] grid max-h-[90vh] w-full max-w-lg gap-3 overflow-y-auto p-4" onSubmit={submit}>
      <div className="flex items-start gap-3"><div className="min-w-0 flex-1"><h3 className="m-0 text-[13px] font-semibold">{destination ? `Edit ${destination.id}` : "Add destination"}</h3><p className="mt-1 text-[9px] text-[var(--text-muted)]">Saved credentials stay in Haven’s private local configuration.</p></div><button aria-label="Close destination editor" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" onClick={onClose} type="button"><X className="size-3.5" /></button></div>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Destination name<input autoFocus={!destination} className={inputClass} disabled={Boolean(destination)} pattern="[A-Za-z0-9_-]+" required value={id} onChange={(event) => setId(event.target.value)} placeholder="family-chat" /></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Provider<select className={inputClass} disabled={Boolean(destination)} value={kind} onChange={(event) => setKind(event.target.value as EditableKind)}>{destination?.kind === "brrr" && <option value="brrr">brrr</option>}{editableKinds.map((provider) => <option key={provider.kind} value={provider.kind}>{providerLabels[provider.kind]}</option>)}</select><small className="font-normal leading-relaxed">{kind === "brrr" ? brrrDescription : editableKinds.find((provider) => provider.kind === kind)?.description}</small></label>
      <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="min-w-0 flex-1"><b className="block text-[10px]">Enabled</b><small className="text-[9px] text-[var(--text-muted)]">Enabled destinations receive Haven alerts.</small></span><input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>
      {kind === "discord" && <SecretField configured={configured} inputClass={inputClass} label="Webhook URL" required={enabled && !configured} value={webhookUrl} onChange={setWebhookUrl} placeholder="https://discord.com/api/webhooks/…" />}
      {kind === "brrr" && <SecretField configured={configured} inputClass={inputClass} label="Webhook key" required={enabled && !configured} value={token} onChange={setToken} placeholder="br_… from the brrr app" />}
      {kind === "ntfy" && <><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Server URL<input className={inputClass} required value={baseUrl} onChange={(event) => setBaseUrl(event.target.value)} placeholder="https://ntfy.sh" /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Topic<input className={inputClass} required={enabled} value={topic} onChange={(event) => setTopic(event.target.value)} placeholder="haven-family" /></label><SecretField configured={configured} inputClass={inputClass} label="Access token (optional)" value={token} onChange={setToken} /></>}
      {kind === "telegram_bot" && <><SecretField configured={configured} inputClass={inputClass} label="Bot token" required={enabled && !configured} value={token} onChange={setToken} /><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Chat ID<input className={inputClass} required={enabled} value={recipient} onChange={(event) => setRecipient(event.target.value)} placeholder="-1001234567890" /></label></>}
      {kind === "pushover" && <><SecretField configured={configured} inputClass={inputClass} label="Application token" required={enabled && !configured} value={token} onChange={setToken} /><SecretField configured={configured} inputClass={inputClass} label="User key" required={enabled && !configured} value={secret} onChange={setSecret} /></>}
      <div className="flex gap-2"><button className="min-h-10 flex-1 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={save.isPending} type="submit">{save.isPending ? "Saving…" : "Save destination"}</button><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-[10px] font-semibold" onClick={onClose} type="button">Cancel</button></div>
      {save.isError && <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">{save.error.message}</p>}
    </form>
  </div>;
}

function SecretField({ configured, inputClass, label, required, value, onChange, placeholder }: {
  configured: boolean;
  inputClass: string;
  label: string;
  required?: boolean;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
}) {
  return <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">{label}<input autoComplete="new-password" className={inputClass} required={required} type="password" value={value} onChange={(event) => onChange(event.target.value)} placeholder={configured ? "Configured — leave blank to keep" : placeholder} /></label>;
}
