import { Check, Eye, Film, ShieldAlert, ShieldCheck } from "lucide-react";
import { useProtectDiagnosticsQuery } from "../queries/useProtectDiagnosticsQuery";

export default function ProtectDiagnosticsPanel() {
  const diagnostics = useProtectDiagnosticsQuery();
  const data = diagnostics.data;
  if (!data || diagnostics.isError) return null;
  const managementAllowed = data.management_access === "allowed";
  const managementDenied = data.management_access === "denied";
  return <section className="mt-3 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4" aria-labelledby="protect-diagnostics-title">
    <div className="flex items-start gap-3"><span className={`grid size-8 shrink-0 place-items-center rounded-lg ${managementDenied ? "bg-[var(--warning-soft)] text-[var(--warning)]" : "bg-[var(--success-soft)] text-[var(--success)]"}`}>{managementDenied ? <ShieldAlert className="size-3.5" /> : <ShieldCheck className="size-3.5" />}</span><div className="min-w-0"><h3 id="protect-diagnostics-title" className="m-0 text-xs font-semibold">Protect access</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{data.detail}</p></div></div>
    <div className="mt-3 flex flex-wrap gap-2 text-[8px] font-semibold uppercase tracking-wide"><span className={`inline-flex items-center gap-1 rounded-full px-2 py-1 ${data.live_view_available ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}><Eye className="size-2.5" />Live view</span><span className={`inline-flex items-center gap-1 rounded-full px-2 py-1 ${data.event_timeline_available ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}><Film className="size-2.5" />Events</span><span className={`inline-flex items-center gap-1 rounded-full px-2 py-1 ${managementAllowed ? "bg-[var(--success-soft)] text-[var(--success)]" : managementDenied ? "bg-[var(--warning-soft)] text-[var(--warning)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}><Check className="size-2.5" />Management {data.management_access}</span></div>
  </section>;
}
