import { useForm } from "@tanstack/react-form";
import { Check, Copy, X } from "lucide-react";
import { useState } from "react";
import { useIssueGuestGrant } from "../queries/useAccessAdmin";

const capabilities = [
  ["home:read", "Home overview", "See general household status and weather."],
  ["devices:read", "View devices", "Read device state and details."],
  ["devices:control", "Control devices", "Operate explicitly permitted devices."],
  ["automations:read", "View automations", "See scenes and automation status."],
  ["automations:control", "Run automations", "Activate explicitly permitted scenes or automations."],
  ["household:read", "View household", "See schedules, activity, and household context."],
  ["media:read", "View media", "See local media and playback status."],
  ["media:control", "Control media", "Operate explicitly permitted media sessions."],
  ["cameras:read", "View cameras", "See explicitly permitted cameras and events."],
] as const;

type Draft = {
  label: string;
  expiresHours: string;
  maxUses: string;
  resourceScopes: string;
  permissions: string[];
};

export default function GuestGrantDialog({ onClose }: { onClose: () => void }) {
  const issue = useIssueGuestGrant();
  const [issued, setIssued] = useState<{ token: string; label: string } | null>(null);
  const [copied, setCopied] = useState(false);
  const form = useForm({
    defaultValues: { label: "", expiresHours: "24", maxUses: "1", resourceScopes: "", permissions: ["home:read"] } satisfies Draft,
    onSubmit: async ({ value }) => {
      const hours = Number(value.expiresHours);
      const maxUses = value.maxUses.trim() ? Number(value.maxUses) : null;
      const result = await issue.mutateAsync({
        label: value.label.trim(),
        permissions: value.permissions,
        resourceScopes: value.resourceScopes.split(",").map((scope) => scope.trim()).filter(Boolean),
        expiresAt: new Date(Date.now() + hours * 3_600_000).toISOString(),
        maxUses,
      });
      setIssued({ token: result.token, label: result.grant.label });
    },
  });
  const copyToken = async () => {
    if (!issued) return;
    await navigator.clipboard.writeText(issued.token);
    setCopied(true);
  };

  if (issued) return <section aria-labelledby="guest-grant-issued" className="grid gap-4 p-4"><header className="flex items-start gap-3"><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="guest-grant-issued">Guest pass created</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Copy this bearer token now. Haven stores only its hash, so it cannot show it again.</p></div><button aria-label="Close guest pass" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" onClick={onClose} type="button"><X className="size-4" /></button></header><div className="rounded-lg bg-[var(--surface-muted)] p-3"><b className="block text-[10px]">{issued.label}</b><code className="mt-2 block break-all rounded-md border border-[var(--separator)] bg-[var(--surface)] p-3 text-[9px]">{issued.token}</code></div><button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={() => void copyToken()} type="button">{copied ? <><Check className="mr-1.5 inline size-3.5" />Copied</> : <><Copy className="mr-1.5 inline size-3.5" />Copy guest token</>}</button></section>;

  return <section aria-labelledby="guest-grant-title">
    <form className="grid gap-4 p-4" onSubmit={(event) => { event.preventDefault(); event.stopPropagation(); void form.handleSubmit(); }}>
      <header className="flex items-start gap-3"><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="guest-grant-title">Create guest pass</h2><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Choose exactly what this pass can reach. Scoped passes cannot open aggregate pages that Haven cannot safely filter.</p></div><button aria-label="Close guest pass" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={issue.isPending} onClick={onClose} type="button"><X className="size-4" /></button></header>
      <form.Field name="label" validators={{ onChange: ({ value }) => value.trim() ? undefined : "Enter a name for this guest." }}>{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Guest or purpose<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onBlur={field.handleBlur} onChange={(event) => field.handleChange(event.target.value)} placeholder="Dog sitter" required value={field.state.value} />{field.state.meta.isTouched && !field.state.meta.isValid && <small className="text-[var(--danger)]">{field.state.meta.errors.join(", ")}</small>}</label>}</form.Field>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><form.Field name="expiresHours">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Valid for<select className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px]" onChange={(event) => field.handleChange(event.target.value)} value={field.state.value}><option value="2">2 hours</option><option value="24">1 day</option><option value="72">3 days</option><option value="168">1 week</option><option value="720">30 days</option></select></label>}</form.Field><form.Field name="maxUses">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Maximum sign-ins<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px]" min="1" onChange={(event) => field.handleChange(event.target.value)} type="number" value={field.state.value} /></label>}</form.Field></div>
      <form.Field name="permissions">{(field) => <fieldset className="grid gap-2 border-0 p-0"><legend className="mb-1 text-[9px] font-medium text-[var(--text-muted)]">Capabilities</legend>{capabilities.map(([value, label, description]) => { const checked = field.state.value.includes(value); return <label className="flex cursor-pointer items-start gap-3 rounded-lg border border-[var(--separator)] p-3" key={value}><input checked={checked} className="mt-0.5 accent-[var(--accent)]" onChange={() => field.handleChange(checked ? field.state.value.filter((permission) => permission !== value) : [...field.state.value, value])} type="checkbox" /><span><b className="block text-[10px]">{label}</b><small className="mt-0.5 block text-[8px] leading-relaxed text-[var(--text-muted)]">{description}</small></span></label>; })}</fieldset>}</form.Field>
      <form.Field name="resourceScopes">{(field) => <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Resource scopes (optional)<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px]" onChange={(event) => field.handleChange(event.target.value)} placeholder="device:kitchen-light, camera:front-door" value={field.state.value} /><small className="font-normal leading-relaxed">Leave empty for all resources covered by the selected capabilities.</small></label>}</form.Field>
      <form.Subscribe selector={(state) => [state.canSubmit, state.values.permissions.length] as const}>{([canSubmit, permissionCount]) => <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={!canSubmit || !permissionCount || issue.isPending} type="submit">{issue.isPending ? "Creating…" : "Create guest pass"}</button>}</form.Subscribe>
      {issue.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{issue.error.message}</p>}
    </form>
  </section>;
}
