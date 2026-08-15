import { KeyRound, LoaderCircle, ShieldCheck, UserRoundCheck, UsersRound } from "lucide-react";
import { useState } from "react";
import { Navigate } from "react-router-dom";
import { authClient } from "../authClient";
import AccessAuditPanel from "../components/AccessAuditPanel";
import AdminUsersPanel from "../components/AdminUsersPanel";
import GuestGrantsPanel from "../components/GuestGrantsPanel";
import Page from "../components/Page";
import { useAdminUsersQuery } from "../queries/useAccessAdmin";

type CurrentSession = { user: { id: string; role?: string | null }; session: { impersonatedBy?: string | null; stepUpRequired?: boolean } };

export default function AdminPage() {
  const session = authClient.useSession();
  const current = session.data as CurrentSession | null;
  const users = useAdminUsersQuery();
  const [verifying, setVerifying] = useState(false);
  const [verificationError, setVerificationError] = useState<string | null>(null);
  if (!current || current.user.role !== "owner" || current.session.impersonatedBy) return <Navigate replace to="/profile" />;
  const verifyAdminActions = async () => {
    setVerifying(true);
    setVerificationError(null);
    const result = await authClient.signIn.passkey();
    setVerifying(false);
    if (result.error) {
      setVerificationError(result.error.message ?? "Passkey verification failed");
      return;
    }
    await session.refetch();
  };
  const accounts = users.data?.users.filter((user) => !user.isAnonymous) ?? [];
  const active = accounts.filter((user) => !user.banned).length;
  return <Page title="Administration" sub="Household identities, delegated access, and security history">
    {current.session.stepUpRequired && <section className="mb-4 flex items-center gap-3 rounded-lg border border-amber-400/40 bg-amber-400/10 p-3 text-[var(--text)]"><KeyRound className="size-4 shrink-0 text-amber-600" /><div className="min-w-0 flex-1"><b className="block text-[10px]">Verify before making security changes</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">Your recent MFA window expired. Read-only administration remains available.</small>{verificationError && <small className="mt-1 block text-[9px] text-[var(--danger)]" role="alert">{verificationError}</small>}</div><button className="min-h-9 shrink-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={verifying} onClick={() => void verifyAdminActions()} type="button">{verifying && <LoaderCircle className="mr-1.5 inline size-3 animate-spin" />}Verify admin actions</button></section>}
    <section className="mb-4 grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1">
      {[{ icon: UsersRound, label: "Accounts", value: accounts.length }, { icon: UserRoundCheck, label: "Active", value: active }, { icon: ShieldCheck, label: "Owners", value: accounts.filter((user) => user.role === "owner").length }].map(({ icon: Icon, label, value }) => <div className="flex items-center gap-3 border-r border-[var(--separator)] px-4 py-3 last:border-r-0 max-sm:border-b max-sm:border-r-0 max-sm:last:border-b-0" key={label}><Icon className="size-4 text-[var(--text-muted)]" /><div><strong className="block text-base leading-none">{value}</strong><small className="mt-1 block text-[8px] text-[var(--text-muted)]">{label}</small></div></div>)}
    </section>
    <div className="grid gap-4"><AdminUsersPanel currentUserId={current.user.id} /><GuestGrantsPanel /><AccessAuditPanel users={accounts} /></div>
  </Page>;
}
