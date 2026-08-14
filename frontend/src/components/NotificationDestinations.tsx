import { BellRing, Check, LoaderCircle, Pencil, Plus, Send, Trash2 } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import {
  useDeleteNotificationDestination,
  useNotificationDestinationsQuery,
  useTestNotificationDestination,
} from "../queries/useNotificationDestinations";
import type {
  NotificationDestination,
  NotificationDestinationKind,
  NotificationFeature,
} from "../types";
import { openHavenDialog } from "../dialogs";
import NotificationDestinationDialog from "./NotificationDestinationDialog";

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

export default function NotificationDestinations() {
  const dialogs = useManager();
  const settings = useNotificationDestinationsQuery();
  const remove = useDeleteNotificationDestination();
  const test = useTestNotificationDestination();
  const current = settings.data;
  const error = settings.error ?? remove.error ?? test.error;

  const openDestination = (destination: NotificationDestination | null) => {
    openHavenDialog(dialogs, {
      id: destination ? `notification-destination-${destination.id}` : "notification-destination-new",
      ariaLabel: destination ? `Edit ${destination.id}` : "Add notification destination",
      render: (close) => <NotificationDestinationDialog destination={destination} onClose={close} />,
    });
  };

  const removeDestination = (destination: NotificationDestination) => {
    if (window.confirm(`${destination.kind === "brrr" ? "Disconnect" : "Remove"} ${destination.id}? Alerts will stop using this destination.`)) {
      remove.mutate(destination.id);
    }
  };

  return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
    <div className="mb-4 flex items-start gap-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><BellRing className="size-4" /></span>
      <div className="min-w-0 flex-1"><h2 className="m-0 text-[13px] font-semibold">Notification destinations</h2><p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Every alert stays in Haven. Add external destinations for the people and channels that should receive it.</p></div>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={!current?.config_writable} onClick={() => openDestination(null)} type="button"><Plus className="size-3.5" />Add</button>
    </div>

    {settings.isPending ? <p className="m-0 flex min-h-20 items-center justify-center gap-2 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Loading destinations…</p> : <div className="grid gap-2">
      {current?.destinations.length ? current.destinations.map((destination) => <DestinationRow
        destination={destination}
        key={destination.id}
        onEdit={() => openDestination(destination)}
        onRemove={() => removeDestination(destination)}
        onTest={() => test.mutate(destination.id)}
        testPending={test.isPending && test.variables === destination.id}
        testSent={test.isSuccess && test.variables === destination.id}
        writable={current.config_writable}
      />) : <p className="m-0 rounded-lg bg-[var(--surface-muted)] p-4 text-center text-[10px] text-[var(--text-muted)]">Alerts are currently local to Haven.</p>}
    </div>}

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
