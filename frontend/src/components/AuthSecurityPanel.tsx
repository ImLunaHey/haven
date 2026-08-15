import { useState } from "react";
import { KeyRound, LoaderCircle, ShieldCheck } from "lucide-react";
import { authClient } from "../authClient";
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
  const passkeys = authClient.useListPasskeys();
  const [operation, setOperation] = useState<"enroll" | "verify" | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const unavailableMessage = passkeyUnavailableMessage();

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
  };

  const count = Array.isArray(passkeys.data) ? passkeys.data.length : 0;
  return (
    <section className="panel settings-section col-span-full border border-[var(--separator)] bg-[var(--surface)] p-4 text-[var(--text)] shadow-[var(--panel-shadow)]">
      <SectionTitle title="Passkey MFA" />
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-[var(--surface-muted)] p-3">
        <span className="flex min-w-0 items-center gap-3">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><KeyRound className="size-4" /></span>
          <span><b className="block text-[10px]">{count ? `${count} passkey${count === 1 ? "" : "s"} enrolled` : "No passkeys enrolled"}</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">{unavailableMessage ?? "Enrollment requires your current password session."}</small></span>
        </span>
        <span className="flex gap-2">
          {count > 0 && <button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" disabled={operation !== null} onClick={verify} type="button"><ShieldCheck className="mr-1.5 inline size-3" />Verify MFA</button>}
          <button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" disabled={operation !== null} onClick={enroll} type="button">{operation === "enroll" && <LoaderCircle className="mr-1.5 inline size-3 animate-spin" />}Add passkey</button>
        </span>
      </div>
      {message && <p className="mb-0 mt-2 text-[9px] text-[var(--text-muted)]" role="status">{message}</p>}
    </section>
  );
}
