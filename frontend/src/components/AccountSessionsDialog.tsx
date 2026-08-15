import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Laptop, LoaderCircle, LogOut, Smartphone, X } from "lucide-react";
import { authClient } from "../authClient";

const queryKey = ["auth", "account", "sessions"] as const;

async function listSessions() {
  const result = await authClient.listSessions();
  if (result.error) throw new Error(result.error.message ?? "Haven could not load your sessions.");
  return result.data ?? [];
}

async function revokeSession(token: string) {
  const result = await authClient.revokeSession({ token });
  if (result.error) throw new Error(result.error.message ?? "Haven could not revoke that session.");
}

async function revokeOtherSessions() {
  const result = await authClient.revokeOtherSessions();
  if (result.error) throw new Error(result.error.message ?? "Haven could not revoke the other sessions.");
}

export default function AccountSessionsDialog({ currentSessionId, onClose }: { currentSessionId?: string | null; onClose: () => void }) {
  const client = useQueryClient();
  const sessions = useQuery({ queryKey, queryFn: listSessions });
  const revoke = useMutation({ mutationFn: revokeSession, onSuccess: () => client.invalidateQueries({ queryKey }) });
  const revokeOthers = useMutation({ mutationFn: revokeOtherSessions, onSuccess: () => client.invalidateQueries({ queryKey }) });
  const pending = revoke.isPending || revokeOthers.isPending;
  const error = sessions.error ?? revoke.error ?? revokeOthers.error;

  return <section aria-labelledby="account-sessions-title" className="p-4">
    <header className="flex items-start gap-3"><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="account-sessions-title">Your signed-in devices</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Review and revoke browsers that can access your Haven account.</p></div><button aria-label="Close device sessions" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={pending} onClick={onClose} type="button"><X className="size-4" /></button></header>
    {sessions.isPending && <div className="grid min-h-28 place-items-center"><LoaderCircle className="size-5 animate-spin text-[var(--text-muted)]" /></div>}
    <div className="mt-4 grid gap-2">{sessions.data?.map((session) => {
      const current = session.id === currentSessionId;
      const mobile = /android|iphone|ipad/i.test(session.userAgent ?? "");
      const Icon = mobile ? Smartphone : Laptop;
      return <article className="flex min-w-0 items-center gap-3 rounded-lg border border-[var(--separator)] p-3" key={session.id}><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)]"><Icon className="size-4" /></span><div className="min-w-0 flex-1"><b className="block truncate text-[10px]">{session.userAgent ?? "Unknown browser"}{current ? " (this device)" : ""}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{session.ipAddress ?? "Local address"} · expires {new Date(session.expiresAt).toLocaleString()}</small></div>{current ? <span className="rounded-full bg-[var(--accent-soft)] px-2 py-1 text-[8px] font-semibold text-[var(--accent)]">Current</span> : <button aria-label={`Sign out session ${session.id}`} className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-2.5 text-[9px] font-semibold text-[var(--danger)]" disabled={pending} onClick={() => revoke.mutate(session.token)} type="button"><LogOut className="size-3.5" />Sign out</button>}</article>;
    })}</div>
    {sessions.data?.length === 0 && <p className="mt-4 rounded-lg bg-[var(--surface-muted)] p-4 text-center text-[10px] text-[var(--text-muted)]">No active sessions were returned.</p>}
    {(sessions.data?.some((session) => session.id !== currentSessionId)) && <button className="mt-3 min-h-10 w-full rounded-lg border border-[color-mix(in_srgb,var(--danger)_30%,var(--separator))] px-4 text-[10px] font-semibold text-[var(--danger)] disabled:opacity-50" disabled={pending} onClick={() => revokeOthers.mutate()} type="button">{revokeOthers.isPending ? "Signing out…" : "Sign out all other devices"}</button>}
    {error && <p className="mb-0 mt-3 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
  </section>;
}
