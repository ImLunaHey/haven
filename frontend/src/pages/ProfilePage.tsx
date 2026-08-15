import { useManager } from "@lucid-softworks/dialog-manager";
import { KeyRound, Laptop, LogOut, ShieldCheck, UserRound } from "lucide-react";
import { Link } from "react-router-dom";
import { authClient } from "../authClient";
import AccountSessionsDialog from "../components/AccountSessionsDialog";
import AuthSecurityPanel from "../components/AuthSecurityPanel";
import ChangePasswordDialog from "../components/ChangePasswordDialog";
import Page from "../components/Page";
import { openHavenDialog } from "../dialogs";
import { useLogout } from "../queries/useLogout";

type ProfileSession = {
  user: {
    id: string;
    name: string;
    email: string;
    username?: string | null;
    role?: string | null;
  };
  session: {
    id?: string | null;
    assurance?: string | null;
    expiresAt?: Date | string | null;
    impersonatedBy?: string | null;
  };
};

export default function ProfilePage() {
  const dialogs = useManager();
  const session = authClient.useSession();
  const logout = useLogout();
  const current = session.data as ProfileSession | null;
  if (!current) return null;
  const role = current.user.role ?? "viewer";
  const assurance = (current.session.assurance ?? "password").replaceAll("_", " + ");
  const expires = current.session.expiresAt
    ? new Date(current.session.expiresAt).toLocaleString()
    : "Managed by Haven";
  const changePassword = () => openHavenDialog(dialogs, { id: "change-password", ariaLabel: "Change password", render: (close) => <ChangePasswordDialog onClose={close} /> });
  const manageSessions = () => openHavenDialog(dialogs, { id: "account-sessions", ariaLabel: "Your signed-in devices", render: (close) => <AccountSessionsDialog currentSessionId={current.session.id} onClose={close} /> });

  return (
    <Page title="Profile" sub="Your identity and sign-in security">
      <div className="grid grid-cols-2 gap-4 max-[800px]:grid-cols-1">
        <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-[var(--panel-shadow)]">
          <div className="flex items-center gap-3">
            <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-[var(--accent-soft)] text-[var(--accent)]"><UserRound className="size-5" /></span>
            <div className="min-w-0"><h2 className="m-0 truncate text-sm font-semibold">{current.user.name}</h2><p className="m-0 mt-1 truncate text-[10px] text-[var(--text-muted)]">@{current.user.username ?? current.user.id}</p></div>
            <span className="ml-auto rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] font-semibold capitalize">{role}</span>
          </div>
          <dl className="mt-4 grid gap-0 overflow-hidden rounded-lg border border-[var(--separator)] [&_div]:flex [&_div]:items-center [&_div]:justify-between [&_div]:gap-4 [&_div]:border-b [&_div]:border-[var(--separator)] [&_div]:px-3 [&_div]:py-2.5 [&_div:last-child]:border-b-0 [&_dt]:text-[9px] [&_dt]:text-[var(--text-muted)] [&_dd]:m-0 [&_dd]:truncate [&_dd]:text-[10px] [&_dd]:font-medium">
            <div><dt>Email</dt><dd>{current.user.email}</dd></div>
            <div><dt>Session security</dt><dd className="capitalize">{assurance}</dd></div>
            <div><dt>Session expires</dt><dd>{expires}</dd></div>
          </dl>
          {role === "owner" && !current.session.impersonatedBy && <Link className="mt-3 flex min-h-10 items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] font-semibold no-underline" to="/admin"><ShieldCheck className="size-4 text-[var(--accent)]" />Manage household access</Link>}
          <button className="mt-3 flex min-h-10 w-full items-center justify-center gap-2 rounded-lg border border-[var(--separator)] text-[10px] font-semibold text-[var(--danger)]" disabled={logout.isPending} onClick={() => logout.mutate()} type="button"><LogOut className="size-4" />{logout.isPending ? "Signing out…" : "Sign out"}</button>
        </section>

        <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-[var(--panel-shadow)]">
          <div className="flex items-start gap-3"><span className="grid size-9 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--accent)]"><KeyRound className="size-4" /></span><div><h2 className="m-0 text-xs font-semibold">Local account</h2><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Your account and hardened password hash stay on this Haven server. Breach checks send only an anonymous hash prefix.</p></div></div>
          <div className="mt-4 grid grid-cols-2 gap-2 max-sm:grid-cols-1"><button className="flex min-h-10 items-center justify-center gap-2 rounded-lg border border-[var(--separator)] text-[10px] font-semibold" onClick={changePassword} type="button"><KeyRound className="size-3.5 text-[var(--accent)]" />Change password</button><button className="flex min-h-10 items-center justify-center gap-2 rounded-lg border border-[var(--separator)] text-[10px] font-semibold" onClick={manageSessions} type="button"><Laptop className="size-3.5 text-[var(--accent)]" />Signed-in devices</button></div>
        </section>

        <AuthSecurityPanel />
      </div>
    </Page>
  );
}
