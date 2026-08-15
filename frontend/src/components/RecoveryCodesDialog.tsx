import { Check, Clipboard, KeyRound, LoaderCircle, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import { authClient } from "../authClient";

export default function RecoveryCodesDialog({ onClose }: { onClose: () => void }) {
  const [password, setPassword] = useState("");
  const [codes, setCodes] = useState<string[]>([]);
  const [pending, setPending] = useState(false);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const generate = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setPending(true);
    setError(null);
    try {
      const result = await authClient.twoFactor.generateBackupCodes({ password });
      if (result.error) {
        setError(result.error.message ?? "Haven could not generate recovery codes.");
        return;
      }
      setCodes(result.data?.backupCodes ?? []);
      setPassword("");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Haven could not generate recovery codes.");
    } finally {
      setPending(false);
    }
  };

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(codes.join("\n"));
      setCopied(true);
    } catch {
      setError("Copying was blocked. Select and save the codes manually.");
    }
  };

  return <section aria-labelledby="recovery-codes-title" className="p-4">
    <header className="flex items-start gap-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><KeyRound className="size-4" /></span>
      <div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="recovery-codes-title">Recovery codes</h2><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Use one code if your passkey is unavailable. Each code works once.</p></div>
      <button aria-label="Close recovery codes" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)]" disabled={pending} onClick={onClose} type="button"><X className="size-4" /></button>
    </header>
    {codes.length > 0 ? <div className="mt-4 grid gap-3">
      <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><p className="m-0 text-[9px] font-semibold text-[var(--danger)]">Save these codes now. Haven cannot show them again.</p><div className="mt-3 grid grid-cols-2 gap-2 max-sm:grid-cols-1">{codes.map((code) => <code className="select-all rounded-md bg-[var(--surface)] px-3 py-2 text-center text-[11px]" key={code}>{code}</code>)}</div></div>
      <button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-[10px] font-semibold" onClick={() => void copy()} type="button">{copied ? <Check className="mr-1.5 inline size-3.5" /> : <Clipboard className="mr-1.5 inline size-3.5" />}{copied ? "Copied" : "Copy all codes"}</button>
      <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white" onClick={onClose} type="button">I saved the codes</button>
    </div> : <form className="mt-4 grid gap-3" onSubmit={(event) => void generate(event)}>
      <p className="m-0 rounded-lg border border-[var(--separator)] p-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Generating a new set permanently replaces any existing recovery codes. Confirm with your current password.</p>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">Current password<input autoComplete="current-password" className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => setPassword(event.target.value)} required type="password" value={password} /></label>
      <button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={pending || !password} type="submit">{pending && <LoaderCircle className="mr-1.5 inline size-3.5 animate-spin" />}{pending ? "Generating…" : "Generate recovery codes"}</button>
    </form>}
    {error && <p className="mb-0 mt-3 text-[10px] text-[var(--danger)]" role="alert">{error}</p>}
  </section>;
}
