import {
  Airplay,
  Check,
  Gamepad2,
  KeyRound,
  LoaderCircle,
  Music2,
  Radio,
  ShieldCheck,
  Trash2,
  Tv,
} from "lucide-react";
import { useState, type ComponentType } from "react";
import { useFinishAppleTvPairing } from "../queries/useFinishAppleTvPairing";
import { useForgetAppleTv } from "../queries/useForgetAppleTv";
import { useStartAppleTvPairing } from "../queries/useStartAppleTvPairing";
import type { AppleTvDevice, AppleTvPairStartResult, AppleTvServiceInfo } from "../types";

type PairingRole = {
  label: string;
  shortLabel: string;
  purpose: string;
  settingsName: string;
  icon: ComponentType<{ className?: string }>;
};

const roleFor = (protocol: string): PairingRole => {
  switch (protocol.toLowerCase()) {
    case "companion":
      return { label: "Remote control", shortLabel: "Remote", purpose: "Navigation, power, apps and playback", settingsName: "Haven (Remote)", icon: Gamepad2 };
    case "airplay":
      return { label: "AirPlay media", shortLabel: "AirPlay", purpose: "Media streaming and playback state", settingsName: "Haven (AirPlay)", icon: Airplay };
    case "raop":
      return { label: "Speaker audio", shortLabel: "Audio", purpose: "Audio output and volume", settingsName: "Haven (Audio)", icon: Music2 };
    default:
      return { label: protocol, shortLabel: protocol, purpose: "Local Apple device service", settingsName: `Haven (${protocol})`, icon: Radio };
  }
};

function ServiceRole({ device, service }: { device: AppleTvDevice; service: AppleTvServiceInfo }) {
  const role = roleFor(service.protocol);
  const RoleIcon = role.icon;
  const required = device.required_pairing_protocols.some((protocol) => protocol === service.protocol);
  const status = service.paired ? "Paired" : service.pairing === "notneeded" ? "No pairing needed" : required ? "Needs pairing" : "Available";
  const ready = service.paired || service.pairing === "notneeded";

  return (
    <li className="flex items-center gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface)] px-3.5 py-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--accent)]"><RoleIcon className="size-4" /></span>
      <span className="min-w-0 flex-1">
        <span className="block text-[11px] font-semibold text-[var(--text)]">{role.label}</span>
        <span className="mt-0.5 block text-[10px] leading-snug text-[var(--text-muted)]">{role.purpose}</span>
        <span className="mt-1 block font-mono text-[9px] text-[var(--text-muted)]">Apple TV entry: {role.settingsName}</span>
      </span>
      <span className={`shrink-0 rounded-full px-2.5 py-1 text-[9px] font-semibold ${ready ? "bg-emerald-500/10 text-emerald-600" : "bg-amber-500/10 text-amber-600"}`}>{status}</span>
    </li>
  );
}

export default function AppleTvDeviceCard({ device }: { device: AppleTvDevice }) {
  const startPairing = useStartAppleTvPairing();
  const finishPairing = useFinishAppleTvPairing();
  const forget = useForgetAppleTv();
  const [pairing, setPairing] = useState<AppleTvPairStartResult | null>(null);
  const [pin, setPin] = useState("");
  const [confirmForget, setConfirmForget] = useState(false);
  const pending = startPairing.isPending || finishPairing.isPending || forget.isPending;
  const error = startPairing.error ?? finishPairing.error ?? forget.error;
  const hasStoredCredentials = device.services.some((service) => service.paired);

  const begin = (protocol: string) => {
    setConfirmForget(false);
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
    forget.mutate({ identifier: device.identifier }, { onSuccess: () => setConfirmForget(false) });
  };

  const activeRole = pairing ? roleFor(pairing.protocol) : null;

  return (
    <article className="overflow-hidden rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <header className="flex items-start gap-3 p-4 sm:p-5">
        <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-[var(--accent-soft)] text-[var(--accent)]"><Tv className="size-5" /></span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="m-0 truncate text-sm font-semibold">{device.name}</h4>
            <span className={`inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-[9px] font-semibold ${device.paired ? "bg-emerald-500/10 text-emerald-600" : "bg-amber-500/10 text-amber-600"}`}>
              {device.paired ? <Check className="size-3" /> : <KeyRound className="size-3" />}
              {device.paired ? "Ready to control" : "Finish setup"}
            </span>
          </div>
          <p className="m-0 mt-1 text-[11px] text-[var(--text-muted)]">{device.model}{device.version ? ` · ${device.operating_system} ${device.version}` : ""}</p>
          <p className="m-0 mt-1 font-mono text-[9px] text-[var(--text-muted)]">{device.address}</p>
        </div>
      </header>

      <section className="border-t border-[var(--separator)] bg-[var(--surface-muted)] p-4 sm:p-5" aria-label={`${device.name} connection roles`}>
        <div className="mb-3 flex items-start justify-between gap-3">
          <div>
            <h5 className="m-0 text-[11px] font-semibold">Connections on this Apple TV</h5>
            <p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Apple keeps a separate authorization for each job. These are expected to appear as separate Haven entries.</p>
          </div>
          <span className="shrink-0 text-[9px] text-[var(--text-muted)]">{device.services.length} {device.services.length === 1 ? "role" : "roles"}</span>
        </div>
        <ul className="m-0 grid list-none gap-2 p-0">{device.services.map((service) => <ServiceRole device={device} key={`${service.protocol}-${service.port}`} service={service} />)}</ul>
      </section>

      {pairing ? (
        <section className="grid gap-4 border-t border-[var(--separator)] p-4 sm:p-5" aria-label={`Pair ${activeRole?.shortLabel}`}>
          <div className="flex items-start gap-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-full bg-[var(--accent)] text-xs font-bold text-white">1</span>
            <div>
              <h5 className="m-0 text-xs font-semibold">Pair {activeRole?.label}</h5>
              <p className="m-0 mt-1 text-[11px] leading-relaxed text-[var(--text-muted)]">
                {pairing.device_provides_pin
                  ? `Keep this page open. Your Apple TV should now show a PIN for ${activeRole?.settingsName}.`
                  : `On the Apple TV, open Settings › Remotes and Devices and choose ${activeRole?.settingsName}. Enter the Haven PIN shown below.`}
              </p>
            </div>
          </div>
          <div className="flex items-start gap-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-xs font-bold text-[var(--accent)]">2</span>
            <div className="min-w-0 flex-1">
              <label className="block text-[11px] font-semibold" htmlFor={`apple-tv-pin-${device.identifier}`}>{pairing.device_provides_pin ? "Enter the PIN shown on the TV" : "Enter this PIN on the TV"}</label>
              <div className="mt-2 flex gap-2 max-sm:flex-col">
                <input id={`apple-tv-pin-${device.identifier}`} aria-label={`${device.name} pairing PIN`} autoComplete="one-time-code" className="min-h-11 min-w-0 flex-1 rounded-xl border border-[var(--separator)] bg-[var(--surface)] px-4 font-mono text-base tracking-[0.3em] focus:border-[var(--accent)] focus:outline-none" inputMode="numeric" maxLength={8} onChange={(event) => setPin(event.target.value.replaceAll(/\D/g, ""))} placeholder="PIN" readOnly={!pairing.device_provides_pin} value={pin} />
                <button className="inline-flex min-h-11 items-center justify-center gap-2 rounded-xl bg-[var(--accent)] px-5 text-[11px] font-semibold text-white disabled:opacity-45" disabled={pending || !pin} onClick={finish} type="button">{finishPairing.isPending && <LoaderCircle className="size-4 animate-spin" />}Complete pairing</button>
                <button className="min-h-11 rounded-xl border border-[var(--separator)] px-4 text-[11px] font-medium" disabled={pending} onClick={() => setPairing(null)} type="button">Cancel</button>
              </div>
            </div>
          </div>
        </section>
      ) : device.paired ? (
        <footer className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--separator)] px-4 py-3.5 sm:px-5">
          <p className="m-0 flex min-w-0 items-center gap-2 text-[10px] text-[var(--text-muted)]"><ShieldCheck className="size-4 shrink-0 text-emerald-500" />Haven can control this device entirely over your local network.</p>
          {hasStoredCredentials && !confirmForget && <button className="inline-flex min-h-9 items-center gap-2 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-medium text-[var(--text-muted)]" disabled={pending} onClick={() => setConfirmForget(true)} type="button"><Trash2 className="size-3.5" />Remove pairings</button>}
          {hasStoredCredentials && confirmForget && (
            <div className="flex flex-wrap items-center gap-2 rounded-xl bg-red-500/5 p-2">
              <span className="px-1 text-[10px] text-red-600">Remove every stored role for this device?</span>
              <button className="min-h-8 rounded-lg bg-red-600 px-3 text-[10px] font-semibold text-white" disabled={pending} onClick={removePairing} type="button">{forget.isPending ? "Removing…" : "Yes, remove"}</button>
              <button className="min-h-8 rounded-lg border border-[var(--separator)] px-3 text-[10px]" disabled={pending} onClick={() => setConfirmForget(false)} type="button">Keep pairings</button>
            </div>
          )}
        </footer>
      ) : (
        <footer className="border-t border-[var(--separator)] p-4 sm:p-5">
          <h5 className="m-0 text-[11px] font-semibold">Pair the missing connections</h5>
          <p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Start a role here first; Haven will then trigger the matching PIN prompt on the Apple TV.</p>
          <div className="mt-3 flex flex-wrap gap-2">
            {device.required_pairing_protocols.map((protocol) => {
              const role = roleFor(protocol);
              return (
                <button className="inline-flex min-h-10 items-center gap-2 rounded-xl border border-[var(--separator)] bg-[var(--surface)] px-4 text-[10px] font-semibold hover:border-[var(--accent)] disabled:opacity-45" disabled={pending} key={protocol} onClick={() => begin(protocol)} type="button">
                  {startPairing.isPending ? <LoaderCircle className="size-3.5 animate-spin" /> : <KeyRound className="size-3.5" />}
                  Start {role.shortLabel} pairing
                </button>
              );
            })}
          </div>
        </footer>
      )}

      {error && <p className="m-0 border-t border-[var(--separator)] bg-[var(--danger-soft)] px-4 py-3 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
    </article>
  );
}
