import { Check, KeyRound, LoaderCircle, Radio, ShieldCheck, Tv } from "lucide-react";
import { useState } from "react";
import { useFinishAppleTvPairing } from "../queries/useFinishAppleTvPairing";
import { useForgetAppleTv } from "../queries/useForgetAppleTv";
import { useStartAppleTvPairing } from "../queries/useStartAppleTvPairing";
import type { AppleTvDevice, AppleTvPairStartResult } from "../types";

const pairingRole = (protocol: string) => {
  switch (protocol.toLowerCase()) {
    case "companion": return "Remote";
    case "airplay": return "AirPlay";
    case "raop": return "Audio";
    default: return protocol;
  }
};

export default function AppleTvDeviceCard({ device }: { device: AppleTvDevice }) {
  const startPairing = useStartAppleTvPairing();
  const finishPairing = useFinishAppleTvPairing();
  const forget = useForgetAppleTv();
  const [pairing, setPairing] = useState<AppleTvPairStartResult | null>(null);
  const [pin, setPin] = useState("");
  const [confirmForget, setConfirmForget] = useState(false);
  const pending = startPairing.isPending || finishPairing.isPending || forget.isPending;
  const pairingError = startPairing.error ?? finishPairing.error;
  const hasStoredCredentials = device.services.some((service) => service.paired);

  const begin = (protocol: string) => {
    startPairing.mutate(
      { identifier: device.identifier, protocol },
      {
        onSuccess: (session) => {
          setPairing(session);
          setPin(session.device_provides_pin ? "" : "1234");
        },
      },
    );
  };

  const finish = () => {
    if (!pairing) return;
    finishPairing.mutate(
      { session_id: pairing.session_id, pin },
      {
        onSuccess: () => {
          setPairing(null);
          setPin("");
        },
      },
    );
  };

  const removePairing = () => {
    if (!confirmForget) {
      setConfirmForget(true);
      return;
    }
    forget.mutate({ identifier: device.identifier }, { onSuccess: () => setConfirmForget(false) });
  };

  return (
    <article className="overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]">
      <div className="flex items-start gap-3 p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-[var(--surface-muted)] text-[var(--accent)]"><Tv className="size-4.5" /></span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="m-0 truncate text-xs font-semibold">{device.name}</h4>
            <span className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[8px] font-semibold ${device.paired ? "bg-emerald-500/10 text-emerald-500" : "bg-amber-500/10 text-amber-500"}`}>
              {device.paired ? <Check className="size-2.5" /> : <KeyRound className="size-2.5" />}
              {device.paired ? "Local state ready" : "Pairing required"}
            </span>
          </div>
          <p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">{device.model}{device.version ? ` · ${device.operating_system} ${device.version}` : ""}</p>
          <p className="m-0 mt-0.5 font-mono text-[8px] text-[var(--text-muted)]">{device.address}</p>
        </div>
      </div>

      {device.paired ? (
        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--separator)] bg-[var(--surface-muted)] px-4 py-3">
          <p className="m-0 flex min-w-0 items-center gap-2 text-[9px] text-[var(--text-muted)]"><ShieldCheck className="size-3.5 shrink-0 text-emerald-500" />Local power, volume, app launch, playback, and remote controls are ready.</p>
          {hasStoredCredentials && (
            <button className={`min-h-8 rounded-lg border px-3 text-[9px] font-medium ${confirmForget ? "border-red-500/30 bg-red-500/10 text-red-500" : "border-[var(--separator)] text-[var(--text-muted)]"}`} disabled={pending} onClick={removePairing} type="button">
              {forget.isPending ? "Removing…" : confirmForget ? "Confirm remove pairing" : "Forget pairing"}
            </button>
          )}
        </div>
      ) : pairing ? (
        <div className="grid gap-3 border-t border-[var(--separator)] bg-[var(--surface-muted)] p-4">
          <div className="flex items-start gap-3"><KeyRound className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><div><h5 className="m-0 text-[10px] font-semibold">Pair {pairingRole(pairing.protocol)}</h5><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{pairing.device_provides_pin ? "Enter the PIN now shown on your Apple TV." : "Enter 1234 on the Apple TV when it asks for Haven’s PIN, then continue here."}</p></div></div>
          <div className="flex gap-2 max-sm:flex-col">
            <input aria-label={`${device.name} pairing PIN`} autoComplete="one-time-code" className="min-h-10 min-w-0 flex-1 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-sm tracking-[0.25em]" inputMode="numeric" maxLength={8} onChange={(event) => setPin(event.target.value.replaceAll(/\D/g, ""))} placeholder="PIN" value={pin} />
            <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-45" disabled={pending || !pin} onClick={finish} type="button">{finishPairing.isPending && <LoaderCircle className="size-3.5 animate-spin" />}Finish pairing</button>
            <button className="min-h-10 rounded-lg border border-[var(--separator)] px-3 text-[10px]" disabled={pending} onClick={() => setPairing(null)} type="button">Cancel</button>
          </div>
          {pairingError && <p className="m-0 text-[9px] text-[var(--danger)]" role="alert">{pairingError.message}</p>}
        </div>
      ) : (
        <div className="border-t border-[var(--separator)] bg-[var(--surface-muted)] p-4">
          <p className="m-0 mb-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Pair Haven's Remote role once. Haven keeps its controller credentials only in the private local store.</p>
          <div className="flex flex-wrap gap-2">
            {device.required_pairing_protocols.map((protocol) => (
              <button className="inline-flex min-h-9 items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[9px] font-semibold hover:border-[var(--accent)] disabled:opacity-45" disabled={pending} key={protocol} onClick={() => begin(protocol)} type="button">
                {startPairing.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <Radio className="size-3" />}
                Pair {pairingRole(protocol)}
              </button>
            ))}
          </div>
          {pairingError && <p className="m-0 mt-3 text-[9px] text-[var(--danger)]" role="alert">{pairingError.message}</p>}
        </div>
      )}

      <details className="border-t border-[var(--separator)] px-4 py-3 text-[9px] text-[var(--text-muted)]">
        <summary className="cursor-pointer font-medium text-[var(--text)]">Local protocol services</summary>
        <div className="mt-2 grid gap-1.5">{device.services.map((service) => <span className="flex items-center justify-between gap-3" key={`${service.protocol}-${service.port}`}><span className="capitalize">{service.protocol} · port {service.port}</span><span>{service.paired ? "Paired" : service.pairing.replaceAll("_", " ")}</span></span>)}</div>
      </details>
    </article>
  );
}
