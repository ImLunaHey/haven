import { Eye, EyeOff, KeyRound, LoaderCircle, X } from "lucide-react";
import { useReducer, type FormEvent } from "react";
import { authClient } from "../authClient";

type PasswordState = {
  currentPassword: string;
  newPassword: string;
  confirmation: string;
  revokeOtherSessions: boolean;
  showPasswords: boolean;
  pending: boolean;
  error: string | null;
  changed: boolean;
};

const initialState: PasswordState = {
  currentPassword: "",
  newPassword: "",
  confirmation: "",
  revokeOtherSessions: true,
  showPasswords: false,
  pending: false,
  error: null,
  changed: false,
};

export default function ChangePasswordDialog({ onClose, onChanged, required = false }: { onClose: () => void; onChanged?: () => void; required?: boolean }) {
  const [state, update] = useReducer((current: PasswordState, patch: Partial<PasswordState>) => ({ ...current, ...patch }), initialState);
  const { currentPassword, newPassword, confirmation, revokeOtherSessions, showPasswords, pending, error, changed } = state;

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (newPassword.length < 8 || newPassword.length > 128) {
      update({ error: "Your new password must be between 8 and 128 characters." });
      return;
    }
    if (newPassword !== confirmation) {
      update({ error: "The new passwords do not match." });
      return;
    }
    update({ pending: true, error: null });
    try {
      const result = await authClient.changePassword({
        currentPassword,
        newPassword,
        revokeOtherSessions,
      });
      if (result.error) {
        update({ error: result.error.message ?? "Haven could not change your password." });
        return;
      }
      update({ currentPassword: "", newPassword: "", confirmation: "", changed: true });
      onChanged?.();
    } catch (cause) {
      update({ error: cause instanceof Error ? cause.message : "Haven could not change your password." });
    } finally {
      update({ pending: false });
    }
  };

  return <section aria-labelledby="change-password-title" className="p-4">
    <header className="flex items-start gap-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><KeyRound className="size-4" /></span>
      <div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="change-password-title">Change password</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Use 8–128 characters. Known breached passwords are rejected without sending your password.</p></div>
      {!required && <button aria-label="Close password dialog" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={pending} onClick={onClose} type="button"><X className="size-4" /></button>}
    </header>
    {changed ? <div className="mt-4 grid gap-3 rounded-lg bg-[var(--surface-muted)] p-4"><b className="text-[11px]">Password changed</b><p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Your new password is active. {revokeOtherSessions ? "Other devices have been signed out." : "Your other sessions remain signed in."}</p><button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={() => required ? onChanged?.() : onClose()} type="button">Done</button></div> : <form className="mt-4 grid gap-3" onSubmit={(event) => void submit(event)}>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Current password<input autoComplete="current-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => update({ currentPassword: event.target.value })} required type={showPasswords ? "text" : "password"} value={currentPassword} /></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">New password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ newPassword: event.target.value })} required type={showPasswords ? "text" : "password"} value={newPassword} /></label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Confirm new password<input autoComplete="new-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={128} minLength={8} onChange={(event) => update({ confirmation: event.target.value })} required type={showPasswords ? "text" : "password"} value={confirmation} /></label>
      <label className="flex cursor-pointer items-center gap-2 rounded-lg border border-[var(--separator)] p-3 text-[9px]"><input checked={showPasswords} className="accent-[var(--accent)]" onChange={(event) => update({ showPasswords: event.target.checked })} type="checkbox" />{showPasswords ? <EyeOff className="size-3.5 text-[var(--text-muted)]" /> : <Eye className="size-3.5 text-[var(--text-muted)]" />}Show passwords</label>
      <label className="flex cursor-pointer items-start gap-3 rounded-lg border border-[var(--separator)] p-3"><input checked={revokeOtherSessions} className="mt-0.5 accent-[var(--accent)]" onChange={(event) => update({ revokeOtherSessions: event.target.checked })} type="checkbox" /><span><b className="block text-[10px]">Sign out other devices</b><small className="mt-0.5 block text-[8px] leading-relaxed text-[var(--text-muted)]">Keep this browser signed in and revoke every other active session.</small></span></label>
      <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={pending || !currentPassword || !newPassword || !confirmation} type="submit">{pending && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}{pending ? "Changing…" : "Change password"}</button>
      {error && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
    </form>}
  </section>;
}
