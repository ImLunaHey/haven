import { MapPin, RadioTower, Signal } from "lucide-react";
import type { DiscoveredDevice } from "../types";

function numericObservation(device: DiscoveredDevice, kind: string) {
  const value = device.observations.find((observation) => observation.kind === kind)?.value;
  return typeof value === "number" ? value : null;
}

function proximityLabel(distance: number | null) {
  if (distance === null) return "Range estimating";
  if (distance < 1) return "Immediate";
  if (distance < 3) return "Near";
  return "Nearby";
}

export default function IBeaconDetails({ device }: { device: DiscoveredDevice }) {
  const distance = numericObservation(device, "distance");
  const rssi = numericObservation(device, "signal_strength") ?? device.rssi;
  const identity = device.address.match(/^ibeacon:([^:]+):(\d+):(\d+)$/);

  return (
    <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)]" aria-label="iBeacon proximity">
      <div className="flex items-center gap-3 border-b border-[var(--separator)] px-4 py-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-emerald-500/10 text-emerald-500"><RadioTower className="size-4" /></span>
        <div className="min-w-0 flex-1"><strong className="block text-xs">Live proximity beacon</strong><small className="mt-0.5 block text-[9px] leading-relaxed text-[var(--text-muted)]">Presence changes travel through Haven’s realtime and automation pipeline.</small></div>
        <span className="rounded-full bg-emerald-500/10 px-2.5 py-1 text-[9px] font-semibold text-emerald-600 [[data-theme=dark]_&]:text-emerald-400">{proximityLabel(distance)}</span>
      </div>
      <dl className="grid grid-cols-2 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
        <div className="bg-[var(--surface)] px-4 py-3"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><MapPin className="size-3" />Estimated distance</dt><dd className="mt-1 text-sm font-semibold">{distance === null ? "Learning…" : `${distance.toFixed(1)} m`}</dd></div>
        <div className="bg-[var(--surface)] px-4 py-3"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Signal className="size-3" />Signal strength</dt><dd className="mt-1 text-sm font-semibold">{typeof rssi === "number" ? `${rssi} dBm` : "Waiting…"}</dd></div>
      </dl>
      {identity && <p className="m-0 border-t border-[var(--separator)] px-4 py-2.5 text-[9px] text-[var(--text-muted)]">Beacon {identity[2]}:{identity[3]} · UUID {identity[1]}</p>}
    </section>
  );
}
