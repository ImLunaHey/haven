import { Eye, EyeOff, KeyRound, LoaderCircle, Trash2, X } from "lucide-react";
import { useReducer, type FormEvent } from "react";
import { useRemoveAdminUser, useSetAdminUserPassword, type AdminUser } from "../queries/useAccessAdmin";

type ManagementState = {
  password: string;
  confirmation: string;
  showPassword: boolean;
  resetComplete: boolean;
  confirmRemoval: boolean;
  error: string | null;
};

const initialState: ManagementState = {
  password: "",
  confirmation: "",
  showPassword: false,
  resetComplete: false,
  confirmRemoval: false,
  error: null,
};

export default function ManageAccountDialog({ user, onClose }: { user: AdminUser; onClose: () => void }) {
  const resetPassword = useSetAdminUserPassword();
  const remove = useRemoveAdminUser();
  const [state, update] = useReducer((current: ManagementState, patch: Partial<ManagementState>) => ({ ...current, ...patch }), initialState);
  const pending = resetPassword.isPending || remove.isPending;

  const reset = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (state.password.length < 8 || state.password.length > 128) {
      update({ error: "The new password must be between 8 and 128 characters." });
      return;
    }
    if (state.password !== state.confirmation) {
      update({ error: "The passwords do not match." });
      return;
    }
    update({ error: null });
    try {
      await resetPassword.mutateAsync({ userId: user.id, newPassword: state.password });
      update({ password: "", confirmation: "", resetComplete: true });
    } catch {
      // TanStack Query exposes the mutation error below.
    }
  };

  const removeAccount = async () => {
    if (!state.confirmRemoval) {
      update({ confirmRemoval: true });
      return;
    }
    try {
      await remove.mutateAsync(user.id);
      onClose();
    } catch {
      // TanStack Query exposes the mutation error below.
    }
  };

  return <section aria-labelledby="manage-account-title" className="p-4">
    <header className="flex items-start gap-3"><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="manage-account-title">Manage {user.name}</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">@{user.username ?? user.id} · {user.email}</p></div><button aria-label="Close account management" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={pending} onClick={onClose} type="button"><X className="size-4" /></button></header>
    <form className="mt-4 grid gap-3 rounded-lg border border-[var(--separator)] p-4" onSubmit={(event) => void reset(event)}><div className="flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><KeyRound className="size-4" /></span><div><h3 className="m-0 text-[11px] font-semibold">Reset password</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Set a temporary password. This signs out every session and clears passkeys and recovery codes so the account can enroll again.</p></div></div>
      {state.resetComplete && <p className="m-0 rounded-lg bg-[var(--success-soft)] p-3 text-[9px] text-[var(--success)]" role="status">Password reset. {user.name} can sign in with the new password and enroll MFA again.</p>}
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">New password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ password: event.target.value, resetComplete: false })} required type={state.showPassword ? "text" : "password"} value={state.password} /></label><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Confirm new password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ confirmation: event.target.value, resetComplete: false })} required type={state.showPassword ? "text" : "password"} value={state.confirmation} /></label></div>
      <label className="flex cursor-pointer items-center gap-2 text-[9px] text-[var(--text-muted)]"><input checked={state.showPassword} className="accent-[var(--accent)]" onChange={(event) => update({ showPassword: event.target.checked })} type="checkbox" />{state.showPassword ? <EyeOff className="size-3.5" /> : <Eye className="size-3.5" />}Show password</label>
      <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={pending || !state.password || !state.confirmation} type="submit">{resetPassword.isPending && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}{resetPassword.isPending ? "Resetting…" : "Reset password"}</button>
    </form>
    <div className="mt-3 rounded-lg border border-[color-mix(in_srgb,var(--danger)_30%,var(--separator))] p-4"><div className="flex items-start gap-3"><Trash2 className="mt-0.5 size-4 shrink-0 text-[var(--danger)]" /><div><h3 className="m-0 text-[11px] font-semibold">Remove account</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Permanently remove this account, its credentials, passkeys, sessions, and guest passes it created.</p></div></div><button className="mt-3 min-h-10 w-full rounded-lg border border-[color-mix(in_srgb,var(--danger)_30%,var(--separator))] px-4 text-[10px] font-semibold text-[var(--danger)] disabled:opacity-50" disabled={pending} onClick={() => void removeAccount()} type="button">{remove.isPending && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}{remove.isPending ? "Removing…" : state.confirmRemoval ? `Confirm remove ${user.name}` : "Remove account"}</button>{state.confirmRemoval && <p className="mb-0 mt-2 text-[9px] leading-relaxed text-[var(--danger)]">This cannot be undone. Select the button again to confirm.</p>}</div>
    {(state.error || resetPassword.isError || remove.isError) && <p className="mb-0 mt-3 text-[10px] text-[var(--danger)]" role="alert">{state.error ?? resetPassword.error?.message ?? remove.error?.message}</p>}
  </section>;
}
