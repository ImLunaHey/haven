import { Eye, EyeOff, LoaderCircle, UserPlus, X } from "lucide-react";
import { useReducer, type FormEvent } from "react";
import { useCreateAdminUser } from "../queries/useAccessAdmin";

type AccountDraft = {
  name: string;
  username: string;
  email: string;
  password: string;
  confirmation: string;
  role: string;
  showPassword: boolean;
  error: string | null;
  created: boolean;
};

const initialDraft: AccountDraft = {
  name: "",
  username: "",
  email: "",
  password: "",
  confirmation: "",
  role: "viewer",
  showPassword: false,
  error: null,
  created: false,
};

export default function HouseholdAccountDialog({ onClose }: { onClose: () => void }) {
  const create = useCreateAdminUser();
  const [draft, update] = useReducer((current: AccountDraft, patch: Partial<AccountDraft>) => ({ ...current, ...patch }), initialDraft);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const name = draft.name.trim();
    const username = draft.username.trim();
    if (!name) {
      update({ error: "Enter a display name." });
      return;
    }
    if (!/^[A-Za-z0-9_.]{3,30}$/.test(username)) {
      update({ error: "Use 3–30 letters, numbers, underscores, or dots for the username." });
      return;
    }
    if (draft.password.length < 8 || draft.password.length > 128) {
      update({ error: "The temporary password must be between 8 and 128 characters." });
      return;
    }
    if (draft.password !== draft.confirmation) {
      update({ error: "The passwords do not match." });
      return;
    }
    update({ error: null });
    try {
      await create.mutateAsync({ name, username, email: draft.email.trim(), password: draft.password, role: draft.role });
      update({ password: "", confirmation: "", created: true });
    } catch {
      // TanStack Query exposes the mutation error below.
    }
  };

  return <section aria-labelledby="create-account-title" className="p-4">
    <header className="flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><UserPlus className="size-4" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="create-account-title">Add household account</h2><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Create a local Haven login with the official Better Auth account flow.</p></div><button aria-label="Close account dialog" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={create.isPending} onClick={onClose} type="button"><X className="size-4" /></button></header>
    {draft.created ? <div className="mt-4 grid gap-3 rounded-lg bg-[var(--surface-muted)] p-4"><b className="text-[11px]">Account created</b><p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Share the username and temporary password safely. The new household member can sign in immediately.</p><button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={onClose} type="button">Done</button></div> : <form className="mt-4 grid gap-3" onSubmit={(event) => void submit(event)}>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Display name<input autoComplete="name" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => update({ name: event.target.value })} placeholder="Casey" required value={draft.name} /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Username<input autoCapitalize="none" autoComplete="username" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={30} minLength={3} onChange={(event) => update({ username: event.target.value })} pattern="[A-Za-z0-9_.]{3,30}" placeholder="casey" required spellCheck={false} value={draft.username} /></label></div>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Email (optional)<input autoCapitalize="none" autoComplete="email" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => update({ email: event.target.value })} placeholder="casey@example.com" type="email" value={draft.email} /><small className="font-normal leading-relaxed">Haven uses a local placeholder address if this is left empty.</small></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Role<select aria-label="Role" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => update({ role: event.target.value })} value={draft.role}><option value="viewer">Viewer</option><option value="member">Member</option><option value="owner">Owner</option></select><small className="font-normal leading-relaxed">Viewers can observe, members can control the home, and owners can administer access.</small></label>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Temporary password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ password: event.target.value })} required type={draft.showPassword ? "text" : "password"} value={draft.password} /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Confirm password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ confirmation: event.target.value })} required type={draft.showPassword ? "text" : "password"} value={draft.confirmation} /></label></div>
      <label className="flex cursor-pointer items-center gap-2 rounded-lg border border-[var(--separator)] p-3 text-[9px]"><input checked={draft.showPassword} className="accent-[var(--accent)]" onChange={(event) => update({ showPassword: event.target.checked })} type="checkbox" />{draft.showPassword ? <EyeOff className="size-3.5 text-[var(--text-muted)]" /> : <Eye className="size-3.5 text-[var(--text-muted)]" />}Show password</label>
      <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={create.isPending || !draft.name || !draft.username || !draft.password || !draft.confirmation} type="submit">{create.isPending && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}{create.isPending ? "Creating…" : "Create account"}</button>
      {(draft.error || create.isError) && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{draft.error ?? create.error?.message}</p>}
    </form>}
  </section>;
}
