import { useManager } from "@lucid-softworks/dialog-manager";
import { KeyRound, Plus, Trash2 } from "lucide-react";
import { openHavenDialog } from "../dialogs";
import { useGuestGrantsQuery, useRevokeGuestGrant } from "../queries/useAccessAdmin";
import GuestGrantDialog from "./GuestGrantDialog";

export default function GuestGrantsPanel() {
  const dialogs = useManager();
  const grants = useGuestGrantsQuery();
  const revoke = useRevokeGuestGrant();
  const create = () => openHavenDialog(dialogs, { id: "create-guest-grant", ariaLabel: "Create guest pass", size: "lg", render: (close) => <GuestGrantDialog onClose={close} /> });
  return <section className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-[var(--panel-shadow)]" aria-labelledby="guest-grants-title">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] p-4"><span className="grid size-9 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--accent)]"><KeyRound className="size-4" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-xs font-semibold" id="guest-grants-title">Guest passes</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Time-limited bearer access with explicit capabilities and resource scopes.</p></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white" onClick={create} type="button"><Plus className="size-3.5" />Create pass</button></header>
    <div>{grants.data?.map((grant) => { const expired = new Date(grant.expires_at).getTime() <= Date.now(); const inactive = Boolean(grant.revoked_at) || expired; return <article className="flex min-w-0 items-center gap-3 border-b border-[var(--separator)] p-3.5 last:border-b-0" key={grant.id}><span className={`size-2 shrink-0 rounded-full ${inactive ? "bg-[var(--text-muted)]" : "bg-[var(--success)]"}`} /><div className="min-w-0 flex-1"><b className="block truncate text-[10px]">{grant.label}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{grant.permissions.length} capabilities · {grant.uses}{grant.max_uses ? `/${grant.max_uses}` : ""} sign-ins · expires {new Date(grant.expires_at).toLocaleString()}</small></div><span className="rounded-full bg-[var(--surface-muted)] px-2 py-1 text-[8px] font-semibold">{grant.revoked_at ? "Revoked" : expired ? "Expired" : "Active"}</span>{!inactive && <button aria-label={`Revoke ${grant.label}`} className="grid size-8 place-items-center rounded-md border border-[var(--separator)] text-[var(--danger)]" disabled={revoke.isPending} onClick={() => revoke.mutate(grant.id)} type="button"><Trash2 className="size-3.5" /></button>}</article>; })}</div>
    {grants.data?.length === 0 && <p className="m-0 p-5 text-center text-[10px] text-[var(--text-muted)]">No guest passes have been created.</p>}
    {grants.isError && <p className="m-0 p-4 text-[10px] text-[var(--danger)]" role="alert">{grants.error.message}</p>}
    {revoke.isError && <p className="m-0 border-t border-[var(--separator)] p-3 text-[10px] text-[var(--danger)]" role="alert">{revoke.error.message}</p>}
  </section>;
}
