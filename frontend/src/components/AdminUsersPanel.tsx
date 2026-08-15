import { useManager } from "@lucid-softworks/dialog-manager";
import { Ban, KeyRound, LoaderCircle, LogIn, Settings, ShieldCheck, UserPlus, UserRoundCheck } from "lucide-react";
import { openHavenDialog } from "../dialogs";
import { useAdminUsersQuery, useImpersonateUser, useSetUserBan, useSetUserRole, type AdminUser } from "../queries/useAccessAdmin";
import HouseholdAccountDialog from "./HouseholdAccountDialog";
import ManageAccountDialog from "./ManageAccountDialog";
import UserSessionsDialog from "./UserSessionsDialog";

export default function AdminUsersPanel({ currentUserId }: { currentUserId: string }) {
  const dialogs = useManager();
  const users = useAdminUsersQuery();
  const setRole = useSetUserRole();
  const setBan = useSetUserBan();
  const impersonate = useImpersonateUser();
  const openCreateAccount = () => openHavenDialog(dialogs, { id: "create-household-account", ariaLabel: "Add household account", render: (close) => <HouseholdAccountDialog onClose={close} /> });
  const openManageAccount = (user: AdminUser) => openHavenDialog(dialogs, { id: `manage-account-${user.id}`, ariaLabel: `Manage ${user.name}`, render: (close) => <ManageAccountDialog onClose={close} user={user} /> });
  const openSessions = (user: AdminUser) => openHavenDialog(dialogs, { id: `user-sessions-${user.id}`, ariaLabel: `${user.name} sessions`, render: (close) => <UserSessionsDialog onClose={close} user={user} /> });
  const pending = setRole.isPending || setBan.isPending || impersonate.isPending;
  const accounts = users.data?.users.filter((user) => !user.isAnonymous) ?? [];

  return <section className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-[var(--panel-shadow)]" aria-labelledby="admin-users-title">
    <header className="flex flex-wrap items-center gap-3 border-b border-[var(--separator)] p-4"><span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><ShieldCheck className="size-4" /></span><div className="min-w-40 flex-1"><h2 className="m-0 text-xs font-semibold" id="admin-users-title">Household accounts</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Roles apply at the API boundary, not only in this interface.</p></div><span className="text-[9px] text-[var(--text-muted)]">{accounts.length} accounts</span><button className="inline-flex min-h-9 items-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white" onClick={openCreateAccount} type="button"><UserPlus className="size-3.5" />Add account</button></header>
    {users.isPending && <div className="grid min-h-32 place-items-center"><LoaderCircle className="size-5 animate-spin text-[var(--text-muted)]" /></div>}
    <div>{accounts.map((user) => {
      const self = user.id === currentUserId;
      return <article className="flex min-w-0 flex-wrap items-center gap-3 border-b border-[var(--separator)] p-3.5 last:border-b-0" key={user.id}>
        <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${user.banned ? "bg-[var(--danger-soft)] text-[var(--danger)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{user.banned ? <Ban className="size-4" /> : <UserRoundCheck className="size-4" />}</span>
        <div className="min-w-36 flex-1"><b className="block truncate text-[10px]">{user.name}{self ? " (you)" : ""}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">@{user.username ?? user.id} · {user.email}</small></div>
        <label className="sr-only" htmlFor={`role-${user.id}`}>Role for {user.name}</label><select className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2.5 text-[9px] capitalize" disabled={pending || self} id={`role-${user.id}`} onChange={(event) => setRole.mutate({ userId: user.id, role: event.target.value })} value={user.role ?? "viewer"}><option value="owner">Owner</option><option value="member">Member</option><option value="viewer">Viewer</option></select>
        <span className="flex flex-wrap gap-1.5"><button aria-label={`Sessions for ${user.name}`} className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold" onClick={() => openSessions(user)} type="button"><KeyRound className="size-3.5" />Sessions</button>{!self && <button aria-label={`Manage ${user.name}`} className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold" onClick={() => openManageAccount(user)} type="button"><Settings className="size-3.5" />Manage</button>}{!self && !user.banned && user.role !== "owner" && <button aria-label={`View Haven as ${user.name}`} className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold" disabled={pending} onClick={() => impersonate.mutate(user.id)} type="button"><LogIn className="size-3.5" />View as</button>}{!self && <button className={`min-h-9 rounded-md border px-2.5 text-[9px] font-semibold ${user.banned ? "border-[var(--separator)] text-[var(--success)]" : "border-[color-mix(in_srgb,var(--danger)_30%,var(--separator))] text-[var(--danger)]"}`} disabled={pending} onClick={() => setBan.mutate({ userId: user.id, banned: !user.banned })} type="button">{user.banned ? "Enable" : "Disable"}</button>}</span>
      </article>;
    })}</div>
    {users.isError && <p className="m-0 p-4 text-[10px] text-[var(--danger)]" role="alert">{users.error.message}</p>}
    {(setRole.isError || setBan.isError || impersonate.isError) && <p className="m-0 border-t border-[var(--separator)] p-3 text-[10px] text-[var(--danger)]" role="alert">{setRole.error?.message ?? setBan.error?.message ?? impersonate.error?.message}</p>}
  </section>;
}
