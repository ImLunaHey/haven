import { LockKeyhole } from "lucide-react";
import ChangePasswordDialog from "../components/ChangePasswordDialog";

export default function PasswordChangeRequiredPage({ onChanged }: { onChanged: () => void }) {
  return <main className="relative isolate grid min-h-screen place-items-center overflow-hidden px-5 py-9 before:absolute before:-z-10 before:size-[420px] before:translate-x-[38vw] before:-translate-y-[34vh] before:rounded-full before:bg-[#dce7fb] before:opacity-[.58] before:blur-[110px] before:content-[''] [[data-theme=dark]_&]:before:bg-[#30343d]">
    <section className="w-full max-w-[480px] rounded-[26px] border border-[var(--separator)] bg-[var(--surface)] p-5 shadow-[var(--panel-shadow)]">
      <div className="mb-2 flex items-start gap-3 rounded-xl bg-[var(--surface-muted)] p-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><LockKeyhole className="size-4" /></span>
        <div><h1 className="m-0 text-sm font-semibold">Choose a private password</h1><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">An administrator or local recovery set your current password. Change it before Haven unlocks the rest of your home.</p></div>
      </div>
      <ChangePasswordDialog onChanged={onChanged} onClose={() => undefined} required />
    </section>
  </main>;
}
