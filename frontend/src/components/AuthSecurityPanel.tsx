import { useManager } from "@lucid-softworks/dialog-manager";
import { useState } from "react";
import { KeyRound, LifeBuoy, LoaderCircle, Pencil, ShieldCheck } from "lucide-react";
import { authClient } from "../authClient";
import { openHavenDialog } from "../dialogs";
import PasskeyDialog from "./PasskeyDialog";
import RecoveryCodesDialog from "./RecoveryCodesDialog";
import SectionTitle from "./SectionTitle";

function passkeyUnavailableMessage() {
  if (!window.isSecureContext) {
    return "Passkeys are unavailable on this address. Open Haven over HTTPS or from localhost.";
  }
  if (!("PublicKeyCredential" in window)) {
    return "This browser does not support WebAuthn passkeys.";
  }
  return null;
}

export default function AuthSecurityPanel() {
  const dialogs = useManager();
  const session = authClient.useSession();
  const passkeys = authClient.useListPasskeys();
  const [operation, setOperation] = useState<"enroll" | "verify" | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const unavailableMessage = passkeyUnavailableMessage();
  const assurance = (session.data as { session?: { assurance?: string | null } } | null)?.session?.assurance;
  const stronglyVerified = assurance === "passkey" || assurance === "password_and_passkey" || assurance === "recovery";

  const enroll = async () => {
    if (unavailableMessage) {
      setMessage(unavailableMessage);
      return;
    }
    setOperation("enroll");
    setMessage(null);
    const result = await authClient.passkey.addPasskey({ name: "Haven passkey" });
    setOperation(null);
    setMessage(result.error ? (result.error.message ?? "Passkey enrollment failed") : "Passkey enrolled");
    if (!result.error) await passkeys.refetch();
  };

  const verify = async () => {
    if (unavailableMessage) {
      setMessage(unavailableMessage);
      return;
    }
    setOperation("verify");
    setMessage(null);
    const result = await authClient.signIn.passkey();
    setOperation(null);
    setMessage(result.error ? (result.error.message ?? "Passkey verification failed") : "Session upgraded with passkey MFA");
    if (!result.error) await session.refetch();
  };

  const count = Array.isArray(passkeys.data) ? passkeys.data.length : 0;
  const manage = (passkey: NonNullable<typeof passkeys.data>[number]) => openHavenDialog(dialogs, {
    id: `passkey-${passkey.id}`,
    ariaLabel: `Manage ${passkey.name ?? "passkey"}`,
    render: (close) => <PasskeyDialog canDelete={stronglyVerified} onChanged={() => void passkeys.refetch()} onClose={close} passkey={passkey} />,
  });
  const manageRecoveryCodes = () => openHavenDialog(dialogs, {
    id: "recovery-codes",
    ariaLabel: "Manage recovery codes",
    render: (close) => <RecoveryCodesDialog onClose={close} />,
  });
  return (
    <section className="panel settings-section col-span-full border border-[var(--separator)] bg-[var(--surface)] p-4 text-[var(--text)] shadow-[var(--panel-shadow)]">
      <SectionTitle title="Passkey MFA" />
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-[var(--surface-muted)] p-3">
        <span className="flex min-w-0 items-center gap-3">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><KeyRound className="size-4" /></span>
          <span><b className="block text-[10px]">{count ? `${count} passkey${count === 1 ? "" : "s"} enrolled` : "No passkeys enrolled"}</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">{unavailableMessage ?? (count > 0 && !stronglyVerified ? "Verify MFA before managing recovery codes." : "Passkeys provide phishing-resistant account verification.")}</small></span>
        </span>
        <span className="flex gap-2">
          {count > 0 && <button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-45" disabled={operation !== null || !stronglyVerified} onClick={manageRecoveryCodes} type="button"><LifeBuoy className="mr-1.5 inline size-3" />Recovery codes</button>}
          {count > 0 && <button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" disabled={operation !== null} onClick={verify} type="button"><ShieldCheck className="mr-1.5 inline size-3" />Verify MFA</button>}
          <button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-45" disabled={operation !== null || (count > 0 && !stronglyVerified)} onClick={enroll} type="button">{operation === "enroll" && <LoaderCircle className="mr-1.5 inline size-3 animate-spin" />}Add passkey</button>
        </span>
      </div>
      {count > 0 && <div className="mt-2 grid gap-2">{passkeys.data?.map((passkey) => <button className="flex min-h-11 items-center gap-3 rounded-lg border border-[var(--separator)] px-3 text-left" key={passkey.id} onClick={() => manage(passkey)} type="button"><KeyRound className="size-3.5 shrink-0 text-[var(--text-muted)]" /><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{passkey.name ?? "Unnamed passkey"}</b><small className="block text-[8px] text-[var(--text-muted)]">Added {new Date(passkey.createdAt).toLocaleDateString()}</small></span><Pencil className="size-3.5 text-[var(--text-muted)]" /></button>)}</div>}
      {message && <p className="mb-0 mt-2 text-[9px] text-[var(--text-muted)]" role="status">{message}</p>}
    </section>
  );
}
