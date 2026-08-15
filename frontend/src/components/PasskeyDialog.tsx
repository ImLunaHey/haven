import type { Passkey } from "@better-auth/passkey";
import { KeyRound, LoaderCircle, Trash2, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import { authClient } from "../authClient";

export default function PasskeyDialog({ passkey, canDelete, onChanged, onClose }: { passkey: Passkey; canDelete: boolean; onChanged: () => void; onClose: () => void }) {
  const [name, setName] = useState(passkey.name ?? "Haven passkey");
  const [pending, setPending] = useState<"rename" | "delete" | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const rename = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const nextName = name.trim();
    if (!nextName) {
      setError("Enter a name for this passkey.");
      return;
    }
    setPending("rename");
    setError(null);
    const result = await authClient.passkey.updatePasskey({ id: passkey.id, name: nextName });
    setPending(null);
    if (result.error) {
      setError(result.error.message ?? "Haven could not rename this passkey.");
      return;
    }
    onChanged();
    onClose();
  };

  const remove = async () => {
    if (!confirmDelete) {
      setConfirmDelete(true);
      return;
    }
    setPending("delete");
    setError(null);
    const result = await authClient.passkey.deletePasskey({ id: passkey.id });
    setPending(null);
    if (result.error) {
      setError(result.error.message ?? "Haven could not remove this passkey.");
      return;
    }
    onChanged();
    onClose();
  };

  return <section aria-labelledby="passkey-title" className="p-4">
    <header className="flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><KeyRound className="size-4" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="passkey-title">Manage passkey</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Added {new Date(passkey.createdAt).toLocaleDateString()}. Renaming does not change the credential.</p></div><button aria-label="Close passkey dialog" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={pending !== null} onClick={onClose} type="button"><X className="size-4" /></button></header>
    <form className="mt-4 grid gap-3" onSubmit={(event) => void rename(event)}><label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Passkey name<input className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" maxLength={64} onChange={(event) => setName(event.target.value)} required value={name} /></label><button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={pending !== null || name.trim() === (passkey.name ?? "Haven passkey")} type="submit">{pending === "rename" && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}Save name</button></form>
    <div className="mt-4 border-t border-[var(--separator)] pt-4"><button className="min-h-10 w-full rounded-lg border border-[color-mix(in_srgb,var(--danger)_30%,var(--separator))] px-4 text-[10px] font-semibold text-[var(--danger)] disabled:opacity-50" disabled={pending !== null || !canDelete} onClick={() => void remove()} type="button">{pending === "delete" ? <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" /> : <Trash2 className="mr-1.5 inline size-3.5" />}{confirmDelete ? "Confirm remove passkey" : "Remove passkey"}</button>{!canDelete && <p className="mb-0 mt-2 text-[9px] leading-relaxed text-[var(--text-muted)]">Verify MFA from the profile security panel before removing a passkey.</p>}{confirmDelete && <p className="mb-0 mt-2 text-[9px] leading-relaxed text-[var(--danger)]">You will no longer be able to use this passkey to verify MFA or sign in.</p>}</div>
    {error && <p className="mb-0 mt-3 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
  </section>;
}
