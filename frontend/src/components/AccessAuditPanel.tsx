import { History, ShieldCheck } from "lucide-react";
import { useAccessAuditQuery, type AdminUser } from "../queries/useAccessAdmin";

const actionLabels: Record<string, string> = {
  "user.role.changed": "Role changed",
  "user.banned": "Account disabled",
  "user.unbanned": "Account enabled",
  "session.revoked": "Session revoked",
  "session.user_revoked": "All sessions revoked",
  "impersonation.started": "Impersonation started",
  "impersonation.stopped": "Impersonation stopped",
  "guest_grant.issued": "Guest pass issued",
  "guest_grant.redeemed": "Guest pass redeemed",
  "guest_grant.revoked": "Guest pass revoked",
};

export default function AccessAuditPanel({ users }: { users: AdminUser[] }) {
  const audit = useAccessAuditQuery();
  const names = new Map(users.map((user) => [user.id, user.name]));
  return <section className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-[var(--panel-shadow)]" aria-labelledby="access-audit-title">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] p-4"><span className="grid size-9 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]"><History className="size-4" /></span><div><h2 className="m-0 text-xs font-semibold" id="access-audit-title">Security activity</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Local, append-only records of access administration.</p></div></header>
    <div>{audit.data?.map((event) => <article className="flex min-w-0 items-center gap-3 border-b border-[var(--separator)] px-4 py-3 last:border-b-0" key={event.id}><ShieldCheck className="size-3.5 shrink-0 text-[var(--text-muted)]" /><div className="min-w-0 flex-1"><b className="block truncate text-[9px]">{actionLabels[event.action] ?? event.action}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{event.actor_user_id ? names.get(event.actor_user_id) ?? event.actor_user_id : "Guest"}{event.subject_user_id ? ` → ${names.get(event.subject_user_id) ?? event.subject_user_id}` : ""}</small></div><time className="shrink-0 text-[8px] text-[var(--text-muted)]" dateTime={event.created_at}>{new Date(event.created_at).toLocaleString()}</time></article>)}</div>
    {audit.data?.length === 0 && <p className="m-0 p-5 text-center text-[10px] text-[var(--text-muted)]">No access changes recorded yet.</p>}
    {audit.isError && <p className="m-0 p-4 text-[10px] text-[var(--danger)]" role="alert">{audit.error.message}</p>}
  </section>;
}
