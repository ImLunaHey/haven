import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Laptop, LoaderCircle, Trash2, X } from "lucide-react";
import { listUserSessions, revokeUserSession, type AdminUser } from "../queries/useAccessAdmin";

export default function UserSessionsDialog({ user, onClose }: { user: AdminUser; onClose: () => void }) {
  const client = useQueryClient();
  const queryKey = ["auth", "admin", "sessions", user.id] as const;
  const sessions = useQuery({ queryKey, queryFn: () => listUserSessions(user.id) });
  const revoke = useMutation({
    mutationFn: revokeUserSession,
    onSuccess: () => client.invalidateQueries({ queryKey }),
  });
  return (
    <section aria-labelledby="user-sessions-title" className="p-4">
      <header className="flex items-start gap-3"><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="user-sessions-title">{user.name}&apos;s sessions</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Revoke a browser or device without changing the account password.</p></div><button aria-label="Close sessions" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" onClick={onClose} type="button"><X className="size-4" /></button></header>
      <div className="mt-4 grid gap-2">
        {sessions.isPending && <div className="grid min-h-24 place-items-center"><LoaderCircle className="size-5 animate-spin text-[var(--text-muted)]" /></div>}
        {sessions.data?.map((session) => <article className="flex min-w-0 items-center gap-3 rounded-lg border border-[var(--separator)] p-3" key={session.id}><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)]"><Laptop className="size-4" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[10px]">{session.userAgent ?? "Unknown client"}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{session.ipAddress ?? "Local address"} · expires {new Date(session.expiresAt).toLocaleString()}</small></div><button aria-label={`Revoke session ${session.id}`} className="grid size-8 shrink-0 place-items-center rounded-md border border-[var(--separator)] text-[var(--danger)]" disabled={revoke.isPending} onClick={() => revoke.mutate(session.token)} type="button"><Trash2 className="size-3.5" /></button></article>)}
        {sessions.data?.length === 0 && <p className="m-0 rounded-lg bg-[var(--surface-muted)] p-4 text-center text-[10px] text-[var(--text-muted)]">No active sessions.</p>}
        {sessions.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{sessions.error.message}</p>}
        {revoke.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{revoke.error.message}</p>}
      </div>
    </section>
  );
}
