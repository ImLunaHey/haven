import { X } from "lucide-react";
import { useForm } from "@tanstack/react-form";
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

type DestinationDraft = {
  id: string;
  kind: EditableKind;
  enabled: boolean;
  webhookUrl: string;
  baseUrl: string;
  topic: string;
  recipient: string;
  token: string;
  secret: string;
};

const providers: Array<{ kind: Exclude<EditableKind, "brrr">; label: string; description: string }> = [
  { kind: "discord", label: "Discord", description: "Send alerts to a Discord channel using its incoming webhook." },
  { kind: "ntfy", label: "ntfy", description: "Publish to an ntfy topic, including a self-hosted server." },
  { kind: "telegram_bot", label: "Telegram", description: "Send messages through a Telegram bot to one chat." },
  { kind: "pushover", label: "Pushover", description: "Deliver titled push notifications through Pushover." },
];

const brrrDescription = "Deliver native rich alerts to Apple devices through a brrr webhook key.";
const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";

function destinationInput(draft: DestinationDraft): UpsertNotificationDestinationInput {
  return {
    enabled: draft.enabled,
    kind: draft.kind,
    base_url: draft.kind === "discord" ? draft.webhookUrl.trim() || null : draft.kind === "ntfy" ? draft.baseUrl.trim() || null : null,
    token: draft.kind === "brrr" || draft.kind === "ntfy" || draft.kind === "telegram_bot" || draft.kind === "pushover" ? draft.token.trim() || null : null,
    secret: draft.kind === "pushover" ? draft.secret.trim() || null : null,
    recipient: draft.kind === "telegram_bot" ? draft.recipient.trim() || null : null,
    topic: draft.kind === "ntfy" ? draft.topic.trim() || null : null,
  };
}

export default function NotificationDestinationDialog({
  destination,
  onClose,
}: {
  destination: NotificationDestination | null;
  onClose: () => void;
}) {
  const save = useUpsertNotificationDestination();
  const configured = destination?.configured ?? false;
  const form = useForm({
    defaultValues: {
      id: destination?.id ?? "",
      kind: (destination?.kind as EditableKind | undefined) ?? "discord",
      enabled: destination?.enabled ?? true,
      webhookUrl: "",
      baseUrl: destination?.base_url ?? "https://ntfy.sh",
      topic: destination?.topic ?? "",
      recipient: destination?.recipient ?? "",
      token: "",
      secret: "",
    } satisfies DestinationDraft,
    onSubmit: async ({ value }) => {
      try {
        await save.mutateAsync({ id: value.id.trim(), input: destinationInput(value) });
        onClose();
      } catch {
        // The mutation exposes its error in the dialog while keeping the draft available.
      }
    },
  });

  return <section aria-labelledby="notification-destination-title">
    <form className="grid gap-3 p-4" onSubmit={(event) => { event.preventDefault(); event.stopPropagation(); void form.handleSubmit(); }}>
      <header className="flex items-start gap-3">
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-[13px] font-semibold" id="notification-destination-title">{destination ? `Edit ${destination.id}` : "Add destination"}</h2>
          <p className="mt-1 text-[9px] text-[var(--text-muted)]">Saved credentials stay in Haven’s private local configuration.</p>
        </div>
        <button aria-label="Close destination editor" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={save.isPending} onClick={onClose} type="button"><X className="size-3.5" /></button>
      </header>

      <form.Field
        name="id"
        validators={{
          onChange: ({ value }) => !value.trim() ? "Enter a destination name." : /^[A-Za-z0-9_-]+$/.test(value) ? undefined : "Use letters, numbers, dashes, or underscores.",
        }}
      >
        {(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Destination name<input aria-invalid={!field.state.meta.isValid} autoFocus={!destination} className={inputClass} disabled={Boolean(destination)} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} pattern="[A-Za-z0-9_-]+" placeholder="family-chat" required value={field.state.value} />{field.state.meta.isTouched && !field.state.meta.isValid && <small className="text-[var(--danger)]">{field.state.meta.errors.join(", ")}</small>}</label>}
      </form.Field>

      <form.Field name="kind">
        {(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Provider<select className={inputClass} disabled={Boolean(destination)} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value as EditableKind)} value={field.state.value}>{destination?.kind === "brrr" && <option value="brrr">brrr</option>}{providers.map((provider) => <option key={provider.kind} value={provider.kind}>{provider.label}</option>)}</select><small className="font-normal leading-relaxed">{field.state.value === "brrr" ? brrrDescription : providers.find((provider) => provider.kind === field.state.value)?.description}</small></label>}
      </form.Field>

      <form.Field name="enabled">
        {(field) => <label className="flex cursor-pointer items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3"><span className="min-w-0 flex-1"><b className="block text-[10px]">Enabled</b><small className="text-[9px] text-[var(--text-muted)]">Enabled destinations receive Haven alerts.</small></span><input checked={field.state.value} className="peer sr-only" name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>}
      </form.Field>

      <form.Subscribe selector={(state) => [state.values.kind, state.values.enabled] as const}>
        {([kind, enabled]) => <>
          {kind === "discord" && <form.Field name="webhookUrl">{(field) => <SecretField configured={configured} field={field} label="Webhook URL" required={enabled && !configured} placeholder="https://discord.com/api/webhooks/…" />}</form.Field>}
          {kind === "brrr" && <form.Field name="token">{(field) => <SecretField configured={configured} field={field} label="Webhook key" required={enabled && !configured} placeholder="br_… from the brrr app" />}</form.Field>}
          {kind === "ntfy" && <>
            <form.Field name="baseUrl">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Server URL<input className={inputClass} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} placeholder="https://ntfy.sh" required value={field.state.value} /></label>}</form.Field>
            <form.Field name="topic">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Topic<input className={inputClass} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} placeholder="haven-family" required={enabled} value={field.state.value} /></label>}</form.Field>
            <form.Field name="token">{(field) => <SecretField configured={configured} field={field} label="Access token (optional)" />}</form.Field>
          </>}
          {kind === "telegram_bot" && <>
            <form.Field name="token">{(field) => <SecretField configured={configured} field={field} label="Bot token" required={enabled && !configured} />}</form.Field>
            <form.Field name="recipient">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Chat ID<input className={inputClass} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} placeholder="-1001234567890" required={enabled} value={field.state.value} /></label>}</form.Field>
          </>}
          {kind === "pushover" && <>
            <form.Field name="token">{(field) => <SecretField configured={configured} field={field} label="Application token" required={enabled && !configured} />}</form.Field>
            <form.Field name="secret">{(field) => <SecretField configured={configured} field={field} label="User key" required={enabled && !configured} />}</form.Field>
          </>}
        </>}
      </form.Subscribe>

      <form.Subscribe selector={(state) => [state.canSubmit, state.isSubmitting] as const}>
        {([canSubmit, isSubmitting]) => <footer className="flex gap-2"><button className="min-h-10 flex-1 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={!canSubmit || isSubmitting} type="submit">{isSubmitting ? "Saving…" : "Save destination"}</button><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-[10px] font-semibold" disabled={isSubmitting} onClick={onClose} type="button">Cancel</button></footer>}
      </form.Subscribe>
      {save.isError && <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">{save.error.message}</p>}
    </form>
  </section>;
}

type SecretFieldApi = {
  name: string;
  state: { value: string };
  handleBlur: () => void;
  handleChange: (value: string) => void;
};

function SecretField({ configured, field, label, required, placeholder }: {
  configured: boolean;
  field: SecretFieldApi;
  label: string;
  required?: boolean;
  placeholder?: string;
}) {
  return <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">{label}<input autoComplete="new-password" className={inputClass} name={field.name} onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} placeholder={configured ? "Configured — leave blank to keep" : placeholder} required={required} type="password" value={field.state.value} /></label>;
}
