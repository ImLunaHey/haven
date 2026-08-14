import { BellRing, LoaderCircle, Save } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { useNotificationPolicyQuery, useUpdateNotificationPolicy } from "../queries/useNotificationPolicy";
import type { NotificationPriority, UpdateNotificationPolicyInput } from "../types";

const priorities: { value: NotificationPriority; label: string }[] = [
  { value: "low", label: "Low" },
  { value: "normal", label: "Normal" },
  { value: "high", label: "High" },
  { value: "critical", label: "Critical" },
];

export default function NotificationPolicySettings() {
  const settings = useNotificationPolicyQuery();
  const update = useUpdateNotificationPolicy();
  const [form, setForm] = useState<UpdateNotificationPolicyInput | null>(null);

  useEffect(() => {
    if (!settings.data) return;
    const { config_writable: _, ...policy } = settings.data;
    setForm(policy);
  }, [settings.data]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (form) update.mutate(form);
  };
  const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";
  const set = <K extends keyof UpdateNotificationPolicyInput>(key: K, value: UpdateNotificationPolicyInput[K]) => {
    setForm((current) => current ? { ...current, [key]: value } : current);
  };

  return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
    <div className="mb-4 flex items-start gap-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><BellRing className="size-4" /></span>
      <div><h2 className="m-0 text-[13px] font-semibold">Notification behavior</h2><p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Set rich alert defaults once. Every destination receives the same title, priority, expiry, and retry policy.</p></div>
    </div>
    {settings.isPending || !form ? <p className="m-0 flex min-h-20 items-center justify-center gap-2 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Loading notification behavior…</p> : <form className="grid gap-3" onSubmit={submit}>
      <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
        <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Default title<input className={inputClass} maxLength={80} required value={form.title} onChange={(event) => set("title", event.target.value)} /></label>
        <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Sound<input className={inputClass} maxLength={80} required value={form.sound} onChange={(event) => set("sound", event.target.value)} /><small className="font-normal">Used by destinations with native sound support.</small></label>
        <PriorityField inputClass={inputClass} label="Routine priority" value={form.default_priority} onChange={(value) => set("default_priority", value)} />
        <PriorityField inputClass={inputClass} label="Quiet-hours priority" value={form.quiet_hours_priority} onChange={(value) => set("quiet_hours_priority", value)} />
      </div>
      <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
        <KeywordField inputClass={inputClass} label="Critical keywords" value={form.critical_keywords} onChange={(value) => set("critical_keywords", value)} />
        <KeywordField inputClass={inputClass} label="High-priority keywords" value={form.high_priority_keywords} onChange={(value) => set("high_priority_keywords", value)} />
      </div>
      <details className="rounded-lg border border-[var(--separator)] p-3"><summary className="cursor-pointer text-[10px] font-semibold">Delivery reliability</summary><div className="mt-3 grid grid-cols-2 gap-2">
        <NumberField inputClass={inputClass} label="Critical volume" min={0} max={1} step={0.1} value={form.critical_volume} onChange={(value) => set("critical_volume", value)} />
        <NumberField inputClass={inputClass} label="Attempts" min={1} max={5} value={form.max_attempts} onChange={(value) => set("max_attempts", value)} />
        <NumberField inputClass={inputClass} label="Retry delay (seconds)" min={1} max={60} value={form.retry_seconds} onChange={(value) => set("retry_seconds", value)} />
        <NumberField inputClass={inputClass} label="Expires after (minutes)" min={1} max={1440} value={form.expiration_minutes} onChange={(value) => set("expiration_minutes", value)} />
      </div></details>
      <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={update.isPending || !settings.data?.config_writable} type="submit"><Save className="size-3.5" />{update.isPending ? "Saving…" : "Save behavior"}</button>
      {(settings.isError || update.isError) && <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">{update.error?.message ?? "Notification behavior is temporarily unavailable."}</p>}
    </form>}
  </section>;
}

function PriorityField({ inputClass, label, value, onChange }: { inputClass: string; label: string; value: NotificationPriority; onChange: (value: NotificationPriority) => void }) {
  return <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">{label}<select className={inputClass} value={value} onChange={(event) => onChange(event.target.value as NotificationPriority)}>{priorities.map((priority) => <option key={priority.value} value={priority.value}>{priority.label}</option>)}</select></label>;
}

function KeywordField({ inputClass, label, value, onChange }: { inputClass: string; label: string; value: string[]; onChange: (value: string[]) => void }) {
  return <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">{label}<textarea className={`${inputClass} min-h-20 py-2`} value={value.join("\n")} onChange={(event) => onChange(event.target.value.split("\n"))} /><small className="font-normal">One phrase per line.</small></label>;
}

function NumberField({ inputClass, label, min, max, step, value, onChange }: { inputClass: string; label: string; min: number; max: number; step?: number; value: number; onChange: (value: number) => void }) {
  return <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">{label}<input className={inputClass} type="number" min={min} max={max} step={step} value={value} onChange={(event) => onChange(event.target.valueAsNumber)} /></label>;
}
