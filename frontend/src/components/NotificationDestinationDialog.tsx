import { X } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpsertNotificationDestination } from "../queries/useNotificationDestinations";
import type {
  NotificationDestination,
  NotificationDestinationKind,
  UpsertNotificationDestinationInput,
} from "../types";

type EditableKind = Extract<
  NotificationDestinationKind,
  "brrr" | "discord" | "ntfy" | "telegram_bot" | "pushover"
>;

const providers: Array<{ kind: Exclude<EditableKind, "brrr">; label: string; description: string }> = [
  { kind: "discord", label: "Discord", description: "Send alerts to a Discord channel using its incoming webhook." },
  { kind: "ntfy", label: "ntfy", description: "Publish to an ntfy topic, including a self-hosted server." },
  { kind: "telegram_bot", label: "Telegram", description: "Send messages through a Telegram bot to one chat." },
  { kind: "pushover", label: "Pushover", description: "Deliver titled push notifications through Pushover." },
];

const brrrDescription = "Deliver native rich alerts to Apple devices through a brrr webhook key.";

export default function NotificationDestinationDialog({
  destination,
  onClose,
}: {
  destination: NotificationDestination | null;
  onClose: () => void;
}) {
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

  return <section aria-labelledby="notification-destination-title">
    <form className="grid gap-3 p-4" onSubmit={submit}>
      <header className="flex items-start gap-3">
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-[13px] font-semibold" id="notification-destination-title">{destination ? `Edit ${destination.id}` : "Add destination"}</h2>
          <p className="mt-1 text-[9px] text-[var(--text-muted)]">Saved credentials stay in Haven’s private local configuration.</p>
        </div>
        <button aria-label="Close destination editor" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={save.isPending} onClick={onClose} type="button"><X className="size-3.5" /></button>
      </header>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Destination name<input autoFocus={!destination} className={inputClass} disabled={Boolean(destination)} pattern="[A-Za-z0-9_-]+" required value={id} onChange={(event) => setId(event.target.value)} placeholder="family-chat" /></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Provider<select className={inputClass} disabled={Boolean(destination)} value={kind} onChange={(event) => setKind(event.target.value as EditableKind)}>{destination?.kind === "brrr" && <option value="brrr">brrr</option>}{providers.map((provider) => <option key={provider.kind} value={provider.kind}>{provider.label}</option>)}</select><small className="font-normal leading-relaxed">{kind === "brrr" ? brrrDescription : providers.find((provider) => provider.kind === kind)?.description}</small></label>
      <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="min-w-0 flex-1"><b className="block text-[10px]">Enabled</b><small className="text-[9px] text-[var(--text-muted)]">Enabled destinations receive Haven alerts.</small></span><input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>
      {kind === "discord" && <SecretField configured={configured} inputClass={inputClass} label="Webhook URL" required={enabled && !configured} value={webhookUrl} onChange={setWebhookUrl} placeholder="https://discord.com/api/webhooks/…" />}
      {kind === "brrr" && <SecretField configured={configured} inputClass={inputClass} label="Webhook key" required={enabled && !configured} value={token} onChange={setToken} placeholder="br_… from the brrr app" />}
      {kind === "ntfy" && <><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Server URL<input className={inputClass} required value={baseUrl} onChange={(event) => setBaseUrl(event.target.value)} placeholder="https://ntfy.sh" /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Topic<input className={inputClass} required={enabled} value={topic} onChange={(event) => setTopic(event.target.value)} placeholder="haven-family" /></label><SecretField configured={configured} inputClass={inputClass} label="Access token (optional)" value={token} onChange={setToken} /></>}
      {kind === "telegram_bot" && <><SecretField configured={configured} inputClass={inputClass} label="Bot token" required={enabled && !configured} value={token} onChange={setToken} /><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Chat ID<input className={inputClass} required={enabled} value={recipient} onChange={(event) => setRecipient(event.target.value)} placeholder="-1001234567890" /></label></>}
      {kind === "pushover" && <><SecretField configured={configured} inputClass={inputClass} label="Application token" required={enabled && !configured} value={token} onChange={setToken} /><SecretField configured={configured} inputClass={inputClass} label="User key" required={enabled && !configured} value={secret} onChange={setSecret} /></>}
      <footer className="flex gap-2"><button className="min-h-10 flex-1 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={save.isPending} type="submit">{save.isPending ? "Saving…" : "Save destination"}</button><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-[10px] font-semibold" disabled={save.isPending} onClick={onClose} type="button">Cancel</button></footer>
      {save.isError && <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">{save.error.message}</p>}
    </form>
  </section>;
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
