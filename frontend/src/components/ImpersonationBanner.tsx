import { LoaderCircle, ShieldAlert } from "lucide-react";
import { useState } from "react";
import { authClient } from "../authClient";

export default function ImpersonationBanner({ name }: { name: string }) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const stop = async () => {
    setPending(true);
    setError(null);
    try {
      const result = await authClient.admin.stopImpersonating();
      if (result.error) throw new Error(result.error.message ?? "Could not return to your owner account");
      window.location.assign("/admin");
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : "Could not return to your owner account";
      setError(message);
    } finally {
      setPending(false);
    }
  };
  return (
    <div className="mb-4 flex items-center gap-3 rounded-lg border border-[color-mix(in_srgb,var(--warning)_40%,var(--separator))] bg-[var(--warning-soft)] px-3.5 py-3" role="status">
      <ShieldAlert className="size-4 shrink-0 text-[var(--warning)]" />
      <p className="m-0 min-w-0 flex-1 text-[10px]"><b>Viewing Haven as {name}.</b> Owner controls are unavailable until you return to your account.</p>
      <button className="min-h-8 shrink-0 rounded-md border border-[color-mix(in_srgb,var(--warning)_35%,var(--separator))] bg-[var(--surface)] px-3 text-[9px] font-semibold" disabled={pending} onClick={stop} type="button">{pending && <LoaderCircle className="mr-1 inline size-3 animate-spin" />}Return to owner</button>
      {error && <span className="sr-only">{error}</span>}
    </div>
  );
}
